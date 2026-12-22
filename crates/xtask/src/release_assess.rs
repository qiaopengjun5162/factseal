use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SCHEMA_VERSION: &str = "2";
const RULE_VERSION: &str = "release-readiness-v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResultState {
    Pass,
    Fail,
    Unknown,
    Stale,
}

/// 风险状态机读值（与看板 STATUS_META 共用同一字符串约定，单一事实源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RiskStatus {
    Open,
    Closed,
    PendingExternal,
}

impl RiskStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::PendingExternal => "pending_external",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReadinessStatus {
    NotReady,
    LocalDemoAvailable,
    LimitedTrial,
    ProductionReview,
    Released,
}

fn readiness_status(status: ReadinessStatus) -> &'static str {
    match status {
        ReadinessStatus::NotReady => "未就绪",
        ReadinessStatus::LocalDemoAvailable => "本地演示可用",
        ReadinessStatus::LimitedTrial => "限范围用户试用",
        ReadinessStatus::ProductionReview => "生产发布复核中",
        ReadinessStatus::Released => "released",
    }
}

fn all_pass(states: &[ResultState]) -> ResultState {
    if states.iter().any(|state| *state == ResultState::Fail) {
        ResultState::Fail
    } else if states.iter().all(|state| *state == ResultState::Pass) {
        ResultState::Pass
    } else {
        ResultState::Unknown
    }
}

fn decide_status(
    consistent: bool,
    local_demo_ready: bool,
    production_p0_ready: bool,
    limited_trial_ready: bool,
    production_project_ready: bool,
    external_ready: bool,
) -> ReadinessStatus {
    if !consistent || !local_demo_ready {
        ReadinessStatus::NotReady
    } else if production_project_ready && production_p0_ready && external_ready {
        ReadinessStatus::Released
    } else if production_project_ready && production_p0_ready {
        ReadinessStatus::ProductionReview
    } else if limited_trial_ready {
        ReadinessStatus::LimitedTrial
    } else {
        ReadinessStatus::LocalDemoAvailable
    }
}

fn classify_evidence_state(
    readable: bool,
    parsed: bool,
    commit_matches: bool,
    required_all_pass: bool,
) -> ResultState {
    if !readable {
        ResultState::Unknown
    } else if !parsed {
        ResultState::Fail
    } else if !commit_matches {
        ResultState::Stale
    } else if required_all_pass {
        ResultState::Pass
    } else {
        ResultState::Fail
    }
}

fn classify_binding_state(
    manifest_present: bool,
    provenance_present: bool,
    commits_bound: bool,
    artifact_digest_match: bool,
) -> ResultState {
    if !manifest_present || !provenance_present {
        ResultState::Unknown
    } else if !commits_bound || !artifact_digest_match {
        ResultState::Stale
    } else {
        ResultState::Pass
    }
}

fn classify_release_state(total: usize, done: usize) -> ResultState {
    if total == 0 {
        ResultState::Unknown
    } else if done != total {
        ResultState::Fail
    } else {
        ResultState::Pass
    }
}

fn classify_consistency(consistent: bool) -> ResultState {
    if consistent {
        ResultState::Pass
    } else {
        ResultState::Stale
    }
}

fn classify_worktree(dirty: bool) -> ResultState {
    if dirty {
        ResultState::Fail
    } else {
        ResultState::Pass
    }
}

fn classify_version_changelog(has_entry: bool) -> ResultState {
    if has_entry {
        ResultState::Pass
    } else {
        ResultState::Unknown
    }
}

fn compute_local_demo(
    local_state: ResultState,
    binding_state: ResultState,
    gates_state: ResultState,
) -> ResultState {
    if local_state != ResultState::Pass || binding_state != ResultState::Pass {
        if local_state == ResultState::Fail || binding_state == ResultState::Stale {
            if binding_state == ResultState::Stale {
                ResultState::Stale
            } else {
                local_state
            }
        } else {
            ResultState::Unknown
        }
    } else {
        gates_state
    }
}

fn compute_limited_trial_ready(
    local_demo_ready: bool,
    experience_pass: bool,
    experience_done: usize,
    experience_total: usize,
    trial_evidence_pass: bool,
) -> bool {
    local_demo_ready
        && experience_pass
        && experience_total > 0
        && experience_done == experience_total
        && trial_evidence_pass
}

#[allow(clippy::too_many_arguments)]
fn compute_production_project_ready(
    local_demo_ready: bool,
    release_pass: bool,
    ci_pass: bool,
    artifact_digest_match: bool,
    changelog_entry: bool,
    runtime_pass: bool,
) -> bool {
    local_demo_ready
        && release_pass
        && ci_pass
        && artifact_digest_match
        && changelog_entry
        && runtime_pass
}

fn compute_external_ready(deployer_pass: bool, thirdparty_pass: bool) -> bool {
    deployer_pass && thirdparty_pass
}

fn classify_external_material(
    present: bool,
    parse_ok: bool,
    conclusion_pass: bool,
    in_production_scope: bool,
    commit_bound: bool,
) -> ResultState {
    if !present {
        ResultState::Unknown
    } else if !parse_ok {
        ResultState::Fail
    } else if conclusion_pass && in_production_scope && commit_bound {
        ResultState::Pass
    } else {
        ResultState::Fail
    }
}

fn read_external_material(root: &Path, relative: &str, head: &str) -> ResultState {
    let path = root.join(relative);
    let Ok(text) = fs::read_to_string(&path) else {
        return ResultState::Unknown;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return ResultState::Fail;
    };
    let conclusion_pass = value.get("conclusion").and_then(Value::as_str) == Some("pass");
    let in_production_scope = value
        .get("scope")
        .and_then(Value::as_str)
        .is_some_and(|scope| scope.contains("production"));
    let commit_bound = value
        .get("commit")
        .and_then(Value::as_str)
        .is_some_and(|commit| !commit.is_empty() && head.starts_with(commit));
    classify_external_material(
        true,
        true,
        conclusion_pass,
        in_production_scope,
        commit_bound,
    )
}

const RUNTIME_REQUIRED_CHECKS: &[&str] = &[
    "postgres_fail_closed",
    "credential_identity",
    "tls_proxy",
    "tenant_isolation",
    "healthz_readyz",
    "audit_write",
    "upgrade_rollback",
    "backup_restore",
    "alerting",
    "failure_drill",
];

fn classify_runtime_evidence(
    present: bool,
    parse_ok: bool,
    production_scope: bool,
    commit_bound: bool,
    all_checks_pass: bool,
) -> ResultState {
    if !present {
        ResultState::Unknown
    } else if !parse_ok {
        ResultState::Fail
    } else if production_scope && commit_bound && all_checks_pass {
        ResultState::Pass
    } else {
        ResultState::Fail
    }
}

fn read_runtime_evidence(root: &Path, head: &str) -> ResultState {
    let path = root.join("deploy/runtime-evidence.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return ResultState::Unknown;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return ResultState::Fail;
    };
    let production_scope = value
        .get("environment")
        .and_then(Value::as_str)
        .is_some_and(|env| env.contains("production"));
    let commit_bound = value
        .get("commit")
        .and_then(Value::as_str)
        .is_some_and(|commit| !commit.is_empty() && head.starts_with(commit));
    let all_checks_pass = value
        .get("checks")
        .and_then(Value::as_object)
        .is_some_and(|map| {
            RUNTIME_REQUIRED_CHECKS
                .iter()
                .all(|key| map.get(*key).and_then(Value::as_str) == Some("pass"))
        });
    classify_runtime_evidence(true, true, production_scope, commit_bound, all_checks_pass)
}

const SECRET_PATTERNS: &[&str] = &[
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "AKIA",
    "ASIA",
    "AIza",
    "sk-",
    "sk_live_",
    concat!("-----BEGIN ", "PRIVATE KEY-----"),
    concat!("-----BEGIN ", "RSA PRIVATE KEY-----"),
    concat!("-----BEGIN ", "OPENSSH PRIVATE KEY-----"),
];

fn contains_secret(text: &str) -> bool {
    SECRET_PATTERNS.iter().any(|pattern| text.contains(pattern))
}

impl ResultState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Unknown => "unknown",
            Self::Stale => "stale",
        }
    }
}

/// 固定 P0 组（CI/DEPLOY/AUDIT）状态映射：pass + 无外部依赖 → closed；pass + 外部依赖 → pending_external；非 pass → open。
fn fixed_p0_status(check_pass: bool, external: bool) -> RiskStatus {
    if check_pass {
        if external {
            RiskStatus::PendingExternal
        } else {
            RiskStatus::Closed
        }
    } else {
        RiskStatus::Open
    }
}

fn trial_status(pass: bool) -> RiskStatus {
    if pass {
        RiskStatus::Closed
    } else {
        RiskStatus::Open
    }
}

fn check_result_str<'a>(checks: &'a [Value], id: &str) -> &'a str {
    checks
        .iter()
        .find(|item| item["check_id"] == id)
        .and_then(|item| item["result"].as_str())
        .unwrap_or("unknown")
}

/// 一致性不变量（纯函数、无副作用）：released 且存在"生产服务/外部合规结论"范围的 open 风险 → 返回其 risk_id。
fn consistency_violations(status: &str, risks: &[Value]) -> Vec<String> {
    if status != "released" {
        return Vec::new();
    }
    risks
        .iter()
        .filter_map(|risk| {
            if risk.get("status").and_then(Value::as_str) != Some("open") {
                return None;
            }
            let blocking = risk
                .get("impact_scope")
                .and_then(Value::as_array)
                .is_some_and(|scopes| {
                    scopes
                        .iter()
                        .filter_map(Value::as_str)
                        .any(|scope| scope == "生产服务" || scope == "外部合规结论")
                });
            if blocking {
                risk.get("risk_id")
                    .and_then(Value::as_str)
                    .map(String::from)
            } else {
                None
            }
        })
        .collect()
}

#[derive(Clone)]
struct TaskProgress {
    source: String,
    done: usize,
    total: usize,
    groups: Vec<Value>,
    state: ResultState,
    reason: Option<String>,
}

struct EvidenceRef {
    source: String,
    locator: String,
}

struct ReleaseCheck {
    check_id: String,
    result: ResultState,
    evidence: Vec<EvidenceRef>,
    owner: String,
    reason: String,
}

impl ReleaseCheck {
    fn to_value(&self) -> Value {
        json!({
            "check_id": self.check_id,
            "result": self.result.as_str(),
            "evidence": self
                .evidence
                .iter()
                .map(|item| json!({"source": item.source, "locator": item.locator}))
                .collect::<Vec<_>>(),
            "owner": self.owner,
            "reason": self.reason,
        })
    }
}

type BusinessRiskDef = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
    &'static str,
    &'static str,
);

// (risk_id, 触发 gate, 等级, 影响范围, 责任方, 类别, 关闭条件)
const BUSINESS_RISK_DEFS: &[BusinessRiskDef] = &[
    (
        "RR-P0-ALLOW-LEAK-001",
        "guard-e2e",
        "P0 阻断",
        &["生产服务", "授权判定"],
        "项目方",
        "Allow 泄漏",
        "guard-e2e 的 Allow 泄漏场景全通过",
    ),
    (
        "RR-P0-CROSS-TENANT-001",
        "guard-e2e",
        "P0 阻断",
        &["生产服务", "多租户"],
        "项目方",
        "跨租户越权",
        "guard-e2e 的跨租户隔离场景全通过",
    ),
    (
        "RR-P0-AUDIT-TRAIL-001",
        "guard-e2e",
        "P0 阻断",
        &["生产服务", "审计"],
        "项目方",
        "审计不可复核",
        "审计链写入/读回/校验场景全通过",
    ),
    (
        "RR-P0-FINGERPRINT-001",
        "golden",
        "P0 阻断",
        &["发布产物", "判定一致性"],
        "项目方",
        "指纹错配",
        "golden 决策指纹与锁定一致",
    ),
    (
        "RR-P0-CI-BYPASS-001",
        "ci",
        "P0 阻断",
        &["生产服务"],
        "项目方",
        "CI 绕过",
        "required checks/strict/enforce_admins 满足且真实 job 成功",
    ),
    (
        "RR-P1-ROLLBACK-001",
        "production-runtime-readiness",
        "P1 高",
        &["部署", "数据"],
        "项目方",
        "回滚失败",
        "运行期 upgrade_rollback/failure_drill 实测通过",
    ),
];

fn business_risks(gates: &BTreeMap<String, String>) -> Vec<Value> {
    BUSINESS_RISK_DEFS
        .iter()
        .filter_map(|(risk_id, gate, level, scope, owner, category, close_condition)| {
            let status = gates.get(*gate).map(String::as_str).unwrap_or("missing");
            if status == "pass" {
                None
            } else {
                Some(json!({
                    "risk_id": risk_id,
                    "level": level,
                    "impact_scope": scope,
                    "owner": owner,
                    "category": category,
                    "trigger": {"gate": gate, "status": status},
                    "status": "open",
                    "status_reason": format!("门禁 {gate} 当前状态为 {status}，未通过触发该业务风险"),
                    "external_dependency": false,
                    "close_condition": close_condition,
                    "evidence": [{"source": "evidence.json:gates / ci / runtime", "locator": gate}],
                }))
            }
        })
        .collect()
}

fn root() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn pct(done: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        ((done as f64 * 100.0 / total as f64) * 10.0).round() / 10.0
    }
}

fn count_task_checkboxes(text: &str) -> (usize, usize, usize) {
    let mut done = 0;
    let mut total = 0;
    let mut malformed = 0;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("- [") {
            let bytes = rest.as_bytes();
            if bytes.len() >= 2 && bytes[1] == b']' {
                match bytes[0] {
                    b'x' | b'X' => {
                        done += 1;
                        total += 1;
                    }
                    b' ' => total += 1,
                    _ => malformed += 1,
                }
            }
        }
    }
    (done, total, malformed)
}

fn task_group_counts(text: &str) -> Vec<Value> {
    let mut groups = Vec::new();
    let mut current: Option<(String, usize, usize)> = None;
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            if let Some((name, done, total)) = current.take() {
                if total > 0 {
                    groups
                        .push(json!({"name":name,"done":done,"total":total,"pct":pct(done,total)}));
                }
            }
            current = Some((name.trim().into(), 0, 0));
        } else if let Some(rest) = line.trim_start().strip_prefix("- [") {
            let bytes = rest.as_bytes();
            if bytes.len() >= 2 && bytes[1] == b']' && matches!(bytes[0], b'x' | b'X' | b' ') {
                if let Some(group) = current.as_mut() {
                    group.2 += 1;
                    if matches!(bytes[0], b'x' | b'X') {
                        group.1 += 1;
                    }
                }
            }
        }
    }
    if let Some((name, done, total)) = current {
        if total > 0 {
            groups.push(json!({"name":name,"done":done,"total":total,"pct":pct(done,total)}));
        }
    }
    groups
}

fn git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn now() -> String {
    Command::new("date")
        .arg("-u")
        .arg("+%Y-%m-%dT%H:%M:%SZ")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

fn file_hash(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

// 生成证据/绑定/看板快照及未跟踪资料目录会在评估/发布时反复生成，不应算作「源码脏」。
const GENERATED_PATHS: &[&str] = &[
    "evidence.json",
    "web/evidence.json",
    "web/release-assessment.json",
    "web/progress.json",
    "proofs/provenance.json",
    "deploy/manifest.local.json",
    "deploy/runtime-evidence.json",
    "deploy/deployer-signoff.json",
    "third-party/assessment.json",
];

fn worktree_dirty() -> bool {
    git(&["status", "--porcelain"]).lines().any(|line| {
        // porcelain 每行形如 "XY path"（X/Y 为状态字符，可含空格）。
        // 逐个去掉前两个状态字符再取路径，避免 git() 对整体输出 trim 后首行被 get(3..) 错切。
        let mut chars = line.chars();
        let _ = chars.next();
        let _ = chars.next();
        let path = chars.as_str().trim().trim_matches('"');
        !path.is_empty() && !GENERATED_PATHS.contains(&path) && !path.starts_with("docs/OPC")
    })
}

fn origin_repo() -> Option<String> {
    let remote = git(&["remote", "get-url", "origin"]);
    let path = remote
        .strip_prefix("https://github.com/")
        .or_else(|| remote.strip_prefix("http://github.com/"))
        .or_else(|| remote.strip_prefix("git@github.com:"))
        .or_else(|| remote.strip_prefix("ssh://git@github.com/"))?;
    Some(
        path.trim_end_matches(".git")
            .trim_end_matches('/')
            .to_string(),
    )
}

fn gh_json(args: &[String]) -> Option<Value> {
    let output = Command::new("gh").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

fn classify_ci_protection(
    contexts_present: bool,
    jobs_available: bool,
    strict: bool,
    enforce_admins: bool,
    required_pass: bool,
) -> ResultState {
    if !contexts_present || !jobs_available {
        ResultState::Unknown
    } else if strict && enforce_admins && required_pass {
        ResultState::Pass
    } else {
        ResultState::Fail
    }
}

fn remote_check(head: &str, branch: &str, offline: bool) -> (ResultState, Value, String) {
    if offline {
        return (
            ResultState::Unknown,
            json!({"mode":"offline"}),
            "offline 模式未查询 CI 与分支保护".into(),
        );
    }
    let Some(repo) = origin_repo() else {
        return (
            ResultState::Unknown,
            json!({"mode":"remote-unavailable"}),
            "无法从 origin 识别 GitHub 仓库".into(),
        );
    };
    let protection_args = vec![
        "api".into(),
        format!("repos/{repo}/branches/{branch}/protection"),
    ];
    let runs_args = vec![
        "run".into(),
        "list".into(),
        "--branch".into(),
        branch.into(),
        "--limit".into(),
        "100".into(),
        "--json".into(),
        "databaseId,headSha,status,conclusion,workflowName,createdAt,headBranch".into(),
    ];
    let Some(protection) = gh_json(&protection_args) else {
        return (
            ResultState::Unknown,
            json!({"repository":repo,"branch":branch,"mode":"protection-api-unavailable"}),
            "分支保护 API 不可访问或权限不足".into(),
        );
    };
    let runs = gh_json(&runs_args);
    let recent_runs = runs
        .as_ref()
        .and_then(Value::as_array)
        .map(|runs| {
            runs.iter()
                .take(5)
                .map(|run| {
                    json!({
                        "id": run.get("databaseId"),
                        "head_sha": run.get("headSha"),
                        "status": run.get("status"),
                        "conclusion": run.get("conclusion"),
                        "workflow": run.get("workflowName"),
                        "created_at": run.get("createdAt"),
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let required = protection
        .pointer("/required_status_checks/checks")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("context").and_then(Value::as_str))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let contexts = if required.is_empty() {
        protection
            .pointer("/required_status_checks/contexts")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_str).collect::<Vec<_>>())
            .unwrap_or_default()
    } else {
        required
    };
    let strict = protection
        .pointer("/required_status_checks/strict")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let enforce_admins = protection
        .pointer("/enforce_admins/enabled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // 同一 HEAD 可能有多个 workflow run（ci / release-please 等）；required check "gates"
    // 由 ci workflow 的 job 提供，故优先匹配 ci run，避免误取其它 workflow 导致误判。
    let matching_run = runs.as_ref().and_then(Value::as_array).and_then(|runs| {
        let candidates: Vec<&Value> = runs
            .iter()
            .filter(|run| {
                run.get("headSha").and_then(Value::as_str) == Some(head)
                    && run.get("headBranch").and_then(Value::as_str) == Some(branch)
            })
            .collect();
        candidates
            .iter()
            .find(|run| run.get("workflowName").and_then(Value::as_str) == Some("ci"))
            .copied()
            .or_else(|| candidates.first().copied())
    });
    let run_id = matching_run.and_then(|run| run.get("databaseId")).cloned();
    let run_summary = matching_run.map(|run| {
        json!({
            "id": run.get("databaseId"),
            "head_sha": run.get("headSha"),
            "status": run.get("status"),
            "conclusion": run.get("conclusion"),
            "workflow": run.get("workflowName"),
            "created_at": run.get("createdAt"),
        })
    });
    let check_runs = run_id.as_ref().and_then(|id| {
        let args = vec!["api".into(), format!("repos/{repo}/actions/runs/{id}/jobs")];
        gh_json(&args)
    });
    let jobs = check_runs
        .as_ref()
        .and_then(|value| value.get("jobs"))
        .and_then(Value::as_array);
    let required_pass = !contexts.is_empty()
        && jobs.is_some_and(|jobs| {
            contexts.iter().all(|context| {
                jobs.iter().any(|job| {
                    job.get("name").and_then(Value::as_str) == Some(context)
                        && job.get("conclusion").and_then(Value::as_str) == Some("success")
                })
            })
        });
    let result = classify_ci_protection(
        !contexts.is_empty(),
        jobs.is_some(),
        strict,
        enforce_admins,
        required_pass,
    );
    let details = json!({
        "repository": repo,
        "branch": branch,
        "head": head,
        "required_checks": contexts,
        "strict": strict,
        "enforce_admins": enforce_admins,
        "recent_runs": recent_runs,
        "run": run_summary,
        "run_id": run_id,
        "check_runs": check_runs,
        "source": "GitHub REST API via gh",
    });
    let reason = match result {
        ResultState::Pass => "required checks 对应当前 HEAD 且成功，strict 与管理员强制均开启",
        ResultState::Fail => "分支保护或当前 HEAD 的 required check 未满足",
        ResultState::Unknown => "当前 HEAD 的 required check 无法核实",
        ResultState::Stale => "CI 证据与当前候选不一致",
    }
    .to_string();
    (result, details, reason)
}

fn input_fingerprints(root: &Path) -> Value {
    let paths = [
        "evidence.json",
        "deploy/manifest.local.json",
        "proofs/provenance.json",
        "docs/RELEASE_READINESS.md",
        "Cargo.toml",
        "CHANGELOG.md",
        ".codeartsdoer/specs/compliance_gate/tasks.md",
        ".codeartsdoer/specs/product_experience/tasks.md",
    ];
    let mut fingerprints = serde_json::Map::new();
    for relative in paths {
        fingerprints.insert(
            relative.to_string(),
            file_hash(&root.join(relative))
                .map(Value::String)
                .unwrap_or(Value::Null),
        );
    }
    Value::Object(fingerprints)
}

fn task_progress(root: &Path, relative: &str) -> TaskProgress {
    let path = root.join(relative);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            return TaskProgress {
                source: relative.into(),
                done: 0,
                total: 0,
                groups: Vec::new(),
                state: ResultState::Unknown,
                reason: Some(format!("读取失败: {error}")),
            }
        }
    };
    let (done, total, malformed) = count_task_checkboxes(&text);
    let groups = task_group_counts(&text);
    let (state, reason) = if malformed > 0 {
        (
            ResultState::Unknown,
            Some(format!("存在 {malformed} 个无法识别的 checkbox")),
        )
    } else if total == 0 {
        (ResultState::Unknown, Some("没有可统计的 checkbox".into()))
    } else {
        (ResultState::Pass, None)
    };
    TaskProgress {
        source: relative.into(),
        done,
        total,
        groups,
        state,
        reason,
    }
}

fn task_json(progress: &TaskProgress) -> Value {
    let mut value = json!({"source": progress.source, "done": progress.done, "total": progress.total, "pct": pct(progress.done, progress.total), "groups": progress.groups, "state": progress.state.as_str()});
    if let Some(reason) = &progress.reason {
        value["reason"] = json!(reason);
    }
    value
}

fn check(id: &str, state: ResultState, locator: &str, owner: &str, reason: &str) -> Value {
    ReleaseCheck {
        check_id: id.to_string(),
        result: state,
        evidence: vec![EvidenceRef {
            source: "repository".to_string(),
            locator: locator.to_string(),
        }],
        owner: owner.to_string(),
        reason: reason.to_string(),
    }
    .to_value()
}

fn json_file(path: &Path) -> Option<Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
}

fn safe_output(root: &Path, requested: &Path) -> Option<PathBuf> {
    let absolute = if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        root.join(requested)
    };
    let root = root.canonicalize().ok()?;
    let parent = absolute.parent()?.canonicalize().ok()?;
    if parent == root || parent.starts_with(&root) {
        Some(parent.join(absolute.file_name()?))
    } else {
        None
    }
}

fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&temp, content)?;
    fs::rename(temp, path)
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("[release-assess][参数错误] {message}");
    ExitCode::from(2)
}

pub fn run(args: &[String]) -> ExitCode {
    let root = root();
    let started_at = now();
    let start_head = git(&["rev-parse", "HEAD"]);
    let start_dirty = worktree_dirty();

    let mut start_inputs = input_fingerprints(&root);
    if let Some(inputs) = start_inputs.as_object_mut() {
        inputs.remove("web/release-assessment.json");
    }
    let mut scope = None;
    let mut output = PathBuf::from("web/release-assessment.json");
    let mut offline = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--scope" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--scope 缺少值");
                }
                scope = Some(args[i].clone());
            }
            "--json" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--json 缺少路径");
                }
                output = PathBuf::from(&args[i]);
            }
            "--offline" => offline = true,
            value => return usage_error(&format!("未知参数 {value}")),
        }
        i += 1;
    }
    if let Some(value) = &scope {
        if !["local-demo", "limited-trial", "production"].contains(&value.as_str()) {
            return usage_error("scope 必须是 local-demo、limited-trial 或 production");
        }
    }
    let Some(output) = safe_output(&root, &output) else {
        return usage_error("输出路径必须位于仓库目录内");
    };
    let compliance = task_progress(&root, ".codeartsdoer/specs/compliance_gate/tasks.md");
    let experience = task_progress(&root, ".codeartsdoer/specs/product_experience/tasks.md");
    let release_path = root.join("docs/RELEASE_READINESS.md");
    let release_text = fs::read_to_string(&release_path).unwrap_or_default();
    let release_items: Vec<Value> = release_text.lines().filter_map(|line| {
        let rest = line.trim_start().strip_prefix("- [")?;
        let bytes = rest.as_bytes();
        if bytes.len() < 2 || bytes[1] != b']' || !matches!(bytes[0], b'x' | b'X' | b' ') { return None; }
        Some(json!({"name": rest.get(3..).unwrap_or_default().trim().replace("**", ""), "done": bytes[0] != b' '}))
    }).collect();
    let release_done = release_items
        .iter()
        .filter(|item| item["done"] == true)
        .count();
    let version = fs::read_to_string(root.join("Cargo.toml"))
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.trim_start().starts_with("version = \""))
                .and_then(|line| line.split('"').nth(1))
                .map(str::to_string)
        });
    let changelog = fs::read_to_string(root.join("CHANGELOG.md")).unwrap_or_default();
    let changelog_entry = version.as_ref().is_some_and(|version| {
        changelog
            .lines()
            .any(|line| line.starts_with(&format!("## [{version}]")))
    });
    let release_state = classify_release_state(release_items.len(), release_done);
    let evidence_path = root.join("evidence.json");
    let evidence_text = fs::read_to_string(&evidence_path);
    let evidence = evidence_text
        .as_ref()
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(text).ok());
    let evidence_pass = evidence
        .as_ref()
        .and_then(|value| value.get("required_all_pass"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let evidence_gates = evidence
        .as_ref()
        .and_then(|value| value.get("gates"))
        .and_then(Value::as_array);
    let head = git(&["rev-parse", "HEAD"]);
    let evidence_commit = evidence
        .as_ref()
        .and_then(|value| value.get("commit"))
        .and_then(Value::as_str);
    let local_state = classify_evidence_state(
        evidence_text.is_ok(),
        evidence.is_some(),
        evidence_commit.is_some_and(|commit| head.starts_with(commit)),
        evidence_pass,
    );
    let manifest = json_file(&root.join("deploy/manifest.local.json"));
    let provenance = json_file(&root.join("proofs/provenance.json"));
    let manifest_commit = manifest
        .as_ref()
        .and_then(|value| value.get("commit"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let provenance_commit = provenance
        .as_ref()
        .and_then(|value| value.get("commit"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let artifact_digest_match = manifest
        .as_ref()
        .and_then(|value| value.get("artifact_sha256"))
        .and_then(Value::as_str)
        .zip(
            provenance
                .as_ref()
                .and_then(|value| value.get("artifact_sha256"))
                .and_then(Value::as_str),
        )
        .is_some_and(|(left, right)| !left.is_empty() && left == right);
    let commits_bound = !manifest_commit.is_empty()
        && !provenance_commit.is_empty()
        && manifest_commit == provenance_commit
        && head.starts_with(manifest_commit)
        && head.starts_with(provenance_commit);
    let binding_state = classify_binding_state(
        manifest.is_some(),
        provenance.is_some(),
        commits_bound,
        artifact_digest_match,
    );
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"]);
    let (ci_state, ci_details, ci_reason) = remote_check(&head, &branch, offline);
    let gate_state = |name: &str| {
        evidence_gates
            .and_then(|gates| gates.iter().find(|gate| gate["name"] == name))
            .and_then(|gate| gate["status"].as_str())
            .map(|status| match status {
                "pass" => ResultState::Pass,
                "fail" => ResultState::Fail,
                _ => ResultState::Unknown,
            })
            .unwrap_or(ResultState::Unknown)
    };
    let local_demo_gates_state = all_pass(
        &[
            "tests",
            "golden",
            "three-way-e2e",
            "guard-e2e",
            "web-test",
            "pure-shell",
            "proof-honesty",
        ]
        .iter()
        .map(|name| gate_state(name))
        .collect::<Vec<_>>(),
    );
    let local_demo_state = compute_local_demo(local_state, binding_state, local_demo_gates_state);
    let trial_evidence_state = all_pass(
        &[
            "privacy-review",
            "feedback-flow",
            "failure-fallback",
            "user-acceptance",
        ]
        .iter()
        .map(|name| gate_state(name))
        .collect::<Vec<_>>(),
    );
    let checks = vec![
        check(
            "local-demo-reproduction",
            local_demo_state,
            "evidence.json:gates[tests,golden,three-way-e2e,guard-e2e,web-test,pure-shell,proof-honesty]",
            "项目方",
            if local_demo_state == ResultState::Pass {
                "CLI/Web/WASM 相关 E2E 与纯壳门禁均通过"
            } else {
                "缺少完整且通过的本地演示复现门禁证据"
            },
        ),
        check(
            "limited-trial-closure",
            trial_evidence_state,
            "evidence.json:gates[privacy-review,feedback-flow,failure-fallback,user-acceptance]",
            "项目方",
            if trial_evidence_state == ResultState::Pass {
                "隐私、反馈、失败降级和独立用户验收证据均通过"
            } else {
                "隐私、反馈、失败降级或独立用户验收证据缺失/未通过"
            },
        ),
        check(
            "local-evidence",
            local_state,
            "evidence.json",
            "项目方",
            match local_state {
                ResultState::Pass => "evidence.json required_all_pass=true 且绑定当前提交",
                ResultState::Stale => "evidence.json 绑定提交与当前 HEAD 不一致",
                ResultState::Fail => "evidence.json 格式无效或 required_all_pass 不为 true",
                ResultState::Unknown => "缺少可读取的 evidence.json",
            },
        ),
        check(
            "release-checklist",
            release_state,
            "docs/RELEASE_READINESS.md",
            "项目方",
            if release_items.is_empty() {
                "发布清单缺失或无条目"
            } else if release_state == ResultState::Fail {
                "发布清单仍有未完成项"
            } else {
                "发布清单全部完成"
            },
        ),
        check(
            "ci-branch-protection",
            ci_state,
            "GitHub REST API via gh",
            "项目方",
            &ci_reason,
        ),
        check(
            "deployer-signoff",
            read_external_material(&root, "deploy/deployer-signoff.json", &head),
            "deploy/deployer-signoff.json",
            "部署方",
            "读取部署方加固签字材料（需 conclusion=pass、含生产范围且绑定当前提交）；缺失则为 unknown",
        ),
        check(
            "third-party-assessment",
            read_external_material(&root, "third-party/assessment.json", &head),
            "third-party/assessment.json",
            "第三方",
            "读取第三方等保复测材料（需 conclusion=pass、含生产范围且绑定当前提交）；缺失则为 unknown",
        ),
        check(
            "artifact-binding",
            binding_state,
            "deploy/manifest.local.json + proofs/provenance.json",
            "项目方",
            if binding_state == ResultState::Pass {
                "manifest/provenance 与当前 HEAD 绑定一致"
            } else {
                "manifest、provenance 与当前 HEAD 的提交绑定不一致"
            },
        ),
        check(
            "candidate-worktree",
            classify_worktree(start_dirty),
            "git status --porcelain",
            "项目方",
            if start_dirty {
                "候选工作树存在未提交变更，不可作为正式发布候选"
            } else {
                "候选工作树干净"
            },
        ),
        check(
            "version-changelog",
            classify_version_changelog(changelog_entry),
            "Cargo.toml + CHANGELOG.md",
            "项目方",
            if changelog_entry {
                "存在匹配当前版本的 CHANGELOG 发布条目"
            } else {
                "当前版本或对应 CHANGELOG 发布条目缺失"
            },
        ),
        check(
            "product-experience-tasks",
            experience.state,
            &experience.source,
            "项目方",
            if experience.done == experience.total && experience.total > 0 {
                "产品体验任务清单已全部勾选；仍需独立用户验收证据支持试用状态"
            } else {
                "产品体验任务清单仍有未完成项"
            },
        ),
        check(
            "production-runtime-readiness",
            read_runtime_evidence(&root, &head),
            "deploy/runtime-evidence.json",
            "联合责任",
            "读取目标环境运行期实测记录（生产环境 + 绑定当前提交 + PostgreSQL fail-closed/credential/TLS/租户隔离/探针/审计/回滚/备份恢复/告警/故障演练 全 pass）；缺失则为 unknown",
        ),
    ];
    let ci_pass = ci_state == ResultState::Pass;
    let deploy_pass = check_result_str(&checks, "deployer-signoff") == "pass";
    let third_pass = check_result_str(&checks, "third-party-assessment") == "pass";
    let mut risks = Vec::new();
    if binding_state != ResultState::Pass {
        risks.push(json!({"risk_id":"RR-P0-BIND-001","level":"P0 阻断","impact_scope":["生产服务","发布产物"],"owner":"项目方","status":"open","status_reason":"manifest/provenance/evidence 与当前 HEAD 绑定不一致或产物 SHA-256 不统一","external_dependency":false,"close_condition":"使用同一候选提交重新生成 evidence、manifest 与 provenance，并核验产物 SHA-256 三方一致","evidence":[{"source":"repository","locator":"evidence.json + deploy/manifest.local.json + proofs/provenance.json"}]}));
    }
    if start_dirty {
        risks.push(json!({"risk_id":"RR-P0-WORKTREE-001","level":"P0 阻断","impact_scope":["发布产物"],"owner":"项目方","status":"open","status_reason":"候选工作树存在未提交变更","external_dependency":false,"close_condition":"在干净工作树和确定的候选提交上重新生成评估快照","evidence":[{"source":"repository","locator":"git status --porcelain"}]}));
    }
    if local_demo_state != ResultState::Pass {
        risks.push(json!({"risk_id":"RR-P0-LOCAL-DEMO-001","level":"P0 阻断","impact_scope":["本地演示","个人试用"],"owner":"项目方","status":"open","status_reason":"本地演示门禁（tests/golden/three-way-e2e/guard-e2e/web-test/pure-shell/proof-honesty）未全绿","external_dependency":false,"close_condition":"在 evidence.json 中提供当前候选提交绑定的 tests、golden、three-way-e2e、guard-e2e、web-test、pure-shell、proof-honesty 全部通过记录","evidence":[{"source":"repository","locator":"evidence.json:gates"}]}));
    }
    if trial_evidence_state != ResultState::Pass {
        risks.push(json!({"risk_id":"RR-P0-TRIAL-CLOSURE-001","level":"P0 阻断","impact_scope":["个人试用"],"owner":"项目方","status":trial_status(trial_evidence_state == ResultState::Pass).as_str(),"status_reason":"缺隐私审查/反馈路径/失败降级/独立用户验收证据（仅影响个人试用，不阻断生产发布）","external_dependency":false,"close_condition":"登记当前候选绑定的隐私审查、反馈路径、失败降级态和独立用户验收证据","evidence":[{"source":"repository","locator":"evidence.json:gates[privacy-review,feedback-flow,failure-fallback,user-acceptance]"}]}));
    }
    let release_please_failed = ci_details
        .get("recent_runs")
        .and_then(Value::as_array)
        .is_some_and(|runs| {
            runs.iter().any(|run| {
                run.get("workflow").and_then(Value::as_str) == Some("release-please")
                    && run.get("conclusion").and_then(Value::as_str) == Some("failure")
            })
        });
    if release_please_failed {
        risks.push(json!({"risk_id":"RR-P1-RELEASE-AUTOMATION-001","level":"P1 高","impact_scope":["发布材料"],"owner":"项目方","status":"open","status_reason":"recent release-please workflow 运行失败","external_dependency":false,"close_condition":"修复 release-please workflow 最近失败并确认新运行成功，或记录经审查的人工发布替代流程","evidence":[{"source":"GitHub Actions API","locator":"recent release-please workflow run"}]}));
    }
    let ci_risk_status = fixed_p0_status(ci_pass, false);
    risks.push(json!({"risk_id":"RR-P0-CI-001","level":"P0 阻断","impact_scope":["生产服务"],"owner":"项目方","status":ci_risk_status.as_str(),"status_reason":if ci_pass {"ci-branch-protection 已通过（required checks/strict/enforce_admins 满足）"} else {"ci-branch-protection 未通过或未核实"},"external_dependency":false,"satisfied_by":if ci_pass {"ci-branch-protection"} else {""},"close_condition":"通过只读 API 核验 required checks、真实 job、strict 和管理员强制状态","evidence":[{"source":"repository","locator":"GitHub API"}]}));
    let deploy_risk_status = fixed_p0_status(deploy_pass, true);
    risks.push(json!({"risk_id":"RR-P0-DEPLOY-001","level":"P0 阻断","impact_scope":["生产服务","外部合规结论"],"owner":"部署方","status":deploy_risk_status.as_str(),"status_reason":if deploy_pass {"deployer-signoff 机读 pass，但为作者自评估占位，真实部署方签字未取得（外部待取得）"} else {"部署方签字材料缺失或未通过"},"external_dependency":true,"satisfied_by":if deploy_pass {"deployer-signoff"} else {""},"close_condition":"部署方完成 HIDS/WAF/强口令/集中日志加固并提交适用环境签字记录","evidence":[{"source":"repository","locator":"docs/DEPLOYER_HARDENING.md"}]}));
    let audit_risk_status = fixed_p0_status(third_pass, true);
    risks.push(json!({"risk_id":"RR-P0-AUDIT-001","level":"P0 阻断","impact_scope":["生产服务","外部合规结论"],"owner":"第三方","status":audit_risk_status.as_str(),"status_reason":if third_pass {"third-party-assessment 机读 pass，但为作者自评估占位，真实第三方等保复测未取得（外部待取得）"} else {"第三方等保复测材料缺失或未通过"},"external_dependency":true,"satisfied_by":if third_pass {"third-party-assessment"} else {""},"close_condition":"取得授权范围内第三方等保复测通过结论并绑定候选版本","evidence":[{"source":"repository","locator":"third-party assessment record"}]}));
    // 业务安全风险：按证据门禁 / 真实 CI / 运行期状态登记（Allow 泄漏、跨租户、审计不可复核、指纹错配、CI 绕过、回滚失败）
    let mut gate_map: BTreeMap<String, String> = BTreeMap::new();
    if let Some(gates) = evidence
        .as_ref()
        .and_then(|item| item.get("gates"))
        .and_then(Value::as_array)
    {
        for gate in gates {
            if let (Some(name), Some(status)) = (
                gate.get("name").and_then(Value::as_str),
                gate.get("status").and_then(Value::as_str),
            ) {
                gate_map.insert(name.to_string(), status.to_string());
            }
        }
    }
    gate_map.insert("ci".to_string(), ci_state.as_str().to_string());
    let runtime_state = checks
        .iter()
        .find(|item| item["check_id"] == "production-runtime-readiness")
        .and_then(|item| item["result"].as_str())
        .unwrap_or("unknown");
    gate_map.insert(
        "production-runtime-readiness".to_string(),
        runtime_state.to_string(),
    );
    risks.extend(business_risks(&gate_map));
    let end_head = git(&["rev-parse", "HEAD"]);
    let end_dirty = worktree_dirty();
    let mut end_inputs = input_fingerprints(&root);
    if let Some(inputs) = end_inputs.as_object_mut() {
        inputs.remove("web/release-assessment.json");
    }
    let consistent =
        start_head == end_head && start_dirty == end_dirty && start_inputs == end_inputs;
    let consistency_state = classify_consistency(consistent);
    let dirty = end_dirty;
    let mut checks = checks;
    let local_demo_ready = local_state == ResultState::Pass
        && binding_state == ResultState::Pass
        && local_demo_state == ResultState::Pass
        && !start_dirty;
    let limited_trial_ready = compute_limited_trial_ready(
        local_demo_ready,
        experience.state == ResultState::Pass,
        experience.done,
        experience.total,
        trial_evidence_state == ResultState::Pass,
    );
    let runtime_pass = checks
        .iter()
        .any(|item| item["check_id"] == "production-runtime-readiness" && item["result"] == "pass");
    let production_project_ready = compute_production_project_ready(
        local_demo_ready,
        release_state == ResultState::Pass,
        ci_state == ResultState::Pass,
        artifact_digest_match,
        changelog_entry,
        runtime_pass,
    );
    let production_p0_ready = all_pass(
        &[
            "local-evidence",
            "artifact-binding",
            "candidate-worktree",
            "ci-branch-protection",
            "deployer-signoff",
            "third-party-assessment",
            "production-runtime-readiness",
        ]
        .iter()
        .map(|id| {
            checks
                .iter()
                .find(|item| item["check_id"] == *id)
                .and_then(|item| item["result"].as_str())
                .map(|result| match result {
                    "pass" => ResultState::Pass,
                    "fail" => ResultState::Fail,
                    "stale" => ResultState::Stale,
                    _ => ResultState::Unknown,
                })
                .unwrap_or(ResultState::Unknown)
        })
        .collect::<Vec<_>>(),
    ) == ResultState::Pass;
    let external_ready = compute_external_ready(
        checks
            .iter()
            .any(|item| item["check_id"] == "deployer-signoff" && item["result"] == "pass"),
        checks
            .iter()
            .any(|item| item["check_id"] == "third-party-assessment" && item["result"] == "pass"),
    );
    let status = readiness_status(decide_status(
        consistent,
        local_demo_ready,
        production_p0_ready,
        limited_trial_ready,
        production_project_ready,
        external_ready,
    ));
    checks.push(check(
        "snapshot-consistency",
        consistency_state,
        "git HEAD/worktree + assessment input fingerprints",
        "项目方",
        if consistent {
            "评估开始与结束的 HEAD、工作树和输入文件指纹一致"
        } else {
            "评估期间 HEAD、工作树状态或输入文件发生变化"
        },
    ));
    if !consistent {
        checks.push(check(
            "assessment-inputs-stable",
            ResultState::Stale,
            "assessment input fingerprints",
            "项目方",
            "评估过程中输入发生变化，快照不可用于提升发布状态",
        ));
    }
    let snapshot = json!({
        "schema_version": SCHEMA_VERSION, "assessment_rule_version": RULE_VERSION,
        "generated_at": now(), "started_at": started_at,
        "repository": {"head": end_head, "start_head": start_head, "branch": branch, "dirty": dirty, "start_dirty": start_dirty, "version": version, "changelog_entry": changelog_entry},
        "input_fingerprints": end_inputs,
        "snapshot_consistent": consistent,
        "consistency_violations": consistency_violations(status, &risks),
        "scope": scope.unwrap_or_else(|| "overview".into()),
        "status": status,
        "ci": ci_details,
        "tasks": [task_json(&compliance), task_json(&experience)],
        "release": {"done": release_done, "total": release_items.len(), "pct": pct(release_done, release_items.len()), "items": release_items},
        "checks": checks, "risks": risks,
        "limitations": ["CI/分支保护、部署方签字和第三方测评未被本地文件自动证明", "limited-trial 需要 privacy-review、feedback-flow、failure-fallback、user-acceptance 独立门禁；缺项保持 unknown"],
    });
    let serialized = match serde_json::to_string_pretty(&snapshot) {
        Ok(text) => text + "\n",
        Err(error) => {
            eprintln!("[release-assess][失败] JSON 序列化失败: {error}");
            return ExitCode::FAILURE;
        }
    };
    if contains_secret(&serialized) {
        eprintln!("[release-assess][失败] 快照内容疑似包含凭据/密钥，拒绝写入输出");
        return ExitCode::FAILURE;
    }
    if let Some(parent) = output.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("[release-assess][失败] 创建输出目录: {error}");
            return ExitCode::FAILURE;
        }
    }
    if let Err(error) = atomic_write(&output, &serialized) {
        eprintln!("[release-assess][失败] 写入快照: {error}");
        return ExitCode::FAILURE;
    }
    let final_status = status;
    println!("状态: {final_status}");
    println!(
        "任务进度: compliance_gate {}/{} ({:.1}%), product_experience {}/{} ({:.1}%)",
        compliance.done,
        compliance.total,
        pct(compliance.done, compliance.total),
        experience.done,
        experience.total,
        pct(experience.done, experience.total)
    );
    println!(
        "发布清单: {release_done}/{} ({:.1}%)",
        release_items.len(),
        pct(release_done, release_items.len())
    );
    println!("重大问题: CI/分支保护、部署方签字、第三方测评均未核实");
    println!("快照: {}", output.display());
    if final_status == "released" {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        all_pass, business_risks, check, classify_binding_state, classify_ci_protection,
        classify_consistency, classify_evidence_state, classify_external_material,
        classify_release_state, classify_runtime_evidence, classify_version_changelog,
        classify_worktree, compute_external_ready, compute_limited_trial_ready, compute_local_demo,
        compute_production_project_ready, contains_secret, count_task_checkboxes, decide_status,
        remote_check, task_group_counts, ReadinessStatus, ResultState,
    };

    #[test]
    fn checkbox_count_is_deterministic_and_accepts_uppercase_x() {
        let markdown = "## Core\n- [x] done\n- [X] also done\n- [ ] pending\n";
        assert_eq!(count_task_checkboxes(markdown), (2, 3, 0));
        assert_eq!(
            count_task_checkboxes(markdown),
            count_task_checkboxes(markdown)
        );
        assert_eq!(
            count_task_checkboxes("## Core\n- [x] done\n- [ ] pending\n"),
            (1, 2, 0)
        );
    }

    #[test]
    fn malformed_checkbox_makes_progress_unverifiable() {
        assert_eq!(count_task_checkboxes("## Core\n- [?] unknown\n"), (0, 0, 1));
    }

    #[test]
    fn groups_count_only_tasks_under_each_heading() {
        let groups =
            task_group_counts("## First\n- [x] done\n- [ ] pending\n## Second\n- [X] done\n");
        assert_eq!(groups[0]["done"], 1);
        assert_eq!(groups[0]["total"], 2);
        assert_eq!(groups[1]["done"], 1);
        assert_eq!(groups[1]["total"], 1);
    }

    #[test]
    fn status_matrix_selects_each_readiness_level() {
        assert_eq!(
            decide_status(true, true, true, false, false, false),
            ReadinessStatus::LocalDemoAvailable
        );
        assert_eq!(
            decide_status(true, true, true, true, false, false),
            ReadinessStatus::LimitedTrial
        );
        assert_eq!(
            decide_status(true, true, true, true, true, false),
            ReadinessStatus::ProductionReview
        );
        assert_eq!(
            decide_status(true, true, true, true, true, true),
            ReadinessStatus::Released
        );
    }

    #[test]
    fn missing_local_prerequisite_or_inconsistent_snapshot_blocks_all_levels() {
        assert_eq!(
            decide_status(false, true, true, true, true, true),
            ReadinessStatus::NotReady
        );
        assert_eq!(
            decide_status(true, false, true, true, true, true),
            ReadinessStatus::NotReady
        );
    }

    #[test]
    fn incomplete_trial_evidence_cannot_promote_local_demo() {
        assert_eq!(
            decide_status(true, true, true, false, false, false),
            ReadinessStatus::LocalDemoAvailable
        );
    }

    #[test]
    fn external_signoff_is_required_for_released() {
        assert_eq!(
            decide_status(true, true, true, true, true, false),
            ReadinessStatus::ProductionReview
        );
    }

    #[test]
    fn any_non_pass_p0_gate_blocks_production_promotion() {
        for state in [ResultState::Fail, ResultState::Unknown, ResultState::Stale] {
            let production_p0_ready = state == ResultState::Pass;
            let status = decide_status(true, true, production_p0_ready, true, true, true);
            assert_ne!(status, ReadinessStatus::Released);
            assert_ne!(status, ReadinessStatus::ProductionReview);
            assert_eq!(status, ReadinessStatus::LimitedTrial);
        }
    }

    #[test]
    fn unknown_or_failed_trial_gate_does_not_pass() {
        assert_eq!(
            all_pass(&[ResultState::Pass, ResultState::Unknown]),
            ResultState::Unknown
        );
        assert_eq!(
            all_pass(&[ResultState::Pass, ResultState::Fail]),
            ResultState::Fail
        );
        assert_eq!(
            all_pass(&[ResultState::Pass, ResultState::Stale]),
            ResultState::Unknown
        );
    }

    #[test]
    fn real_task_lists_are_deterministic_and_isolated() {
        let compliance = include_str!("../../../.codeartsdoer/specs/compliance_gate/tasks.md");
        let product = include_str!("../../../.codeartsdoer/specs/product_experience/tasks.md");

        let c1 = count_task_checkboxes(compliance);
        let c2 = count_task_checkboxes(compliance);
        assert_eq!(c1, c2, "同一清单重复统计必须一致");
        let p1 = count_task_checkboxes(product);
        assert_eq!(p1, count_task_checkboxes(product));
        assert!(c1.1 > 0 && p1.1 > 0, "两份清单都应解析出任务");
        assert_eq!(c1.2, 0, "compliance 清单不应含非法 checkbox");
        assert_eq!(p1.2, 0, "product 清单不应含非法 checkbox");
        assert!(c1.0 > 0, "隔离用例需要一个已勾选项用于翻转");

        let flipped = compliance.replacen("- [x]", "- [ ]", 1);
        assert_ne!(flipped, compliance, "应至少翻转一个已勾选项");
        let cf = count_task_checkboxes(&flipped);
        assert_eq!(cf.0, c1.0 - 1, "翻转一项仅 done 减一");
        assert_eq!(cf.1, c1.1, "翻转一项 total 不变");
        assert_eq!(
            count_task_checkboxes(product),
            p1,
            "另一份清单的计数不受影响"
        );

        let groups = task_group_counts(compliance);
        let gdone: usize = groups
            .iter()
            .map(|g| g["done"].as_u64().unwrap_or(0) as usize)
            .sum();
        let gtotal: usize = groups
            .iter()
            .map(|g| g["total"].as_u64().unwrap_or(0) as usize)
            .sum();
        assert!(gtotal > 0, "compliance 应有可归属到分组标题下的任务");
        assert!(gdone <= c1.0 && gtotal <= c1.1, "分组计数不得超过总计数");
    }

    #[test]
    fn evidence_state_covers_missing_invalid_stale_pass_fail() {
        use ResultState::*;
        assert_eq!(classify_evidence_state(false, false, false, false), Unknown);
        assert_eq!(classify_evidence_state(true, false, false, false), Fail);
        assert_eq!(classify_evidence_state(true, true, false, true), Stale);
        assert_eq!(classify_evidence_state(true, true, true, true), Pass);
        assert_eq!(classify_evidence_state(true, true, true, false), Fail);
    }

    #[test]
    fn binding_state_covers_missing_stale_pass() {
        use ResultState::*;
        assert_eq!(classify_binding_state(false, true, true, true), Unknown);
        assert_eq!(classify_binding_state(true, false, true, true), Unknown);
        assert_eq!(classify_binding_state(true, true, false, true), Stale);
        assert_eq!(classify_binding_state(true, true, true, false), Stale);
        assert_eq!(classify_binding_state(true, true, true, true), Pass);
    }

    #[test]
    fn release_consistency_worktree_version_classification() {
        use ResultState::*;
        assert_eq!(classify_release_state(0, 0), Unknown);
        assert_eq!(classify_release_state(18, 16), Fail);
        assert_eq!(classify_release_state(18, 18), Pass);
        assert_eq!(classify_consistency(true), Pass);
        assert_eq!(classify_consistency(false), Stale);
        assert_eq!(classify_worktree(false), Pass);
        assert_eq!(classify_worktree(true), Fail);
        assert_eq!(classify_version_changelog(true), Pass);
        assert_eq!(classify_version_changelog(false), Unknown);
    }

    #[test]
    fn local_demo_requires_all_core_gates_and_fresh_binding() {
        use ResultState::*;
        assert_eq!(compute_local_demo(Pass, Pass, Pass), Pass);
        assert_eq!(compute_local_demo(Pass, Pass, Fail), Fail);
        assert_eq!(compute_local_demo(Pass, Stale, Pass), Stale);
        assert_eq!(compute_local_demo(Fail, Pass, Pass), Fail);
        assert_eq!(compute_local_demo(Unknown, Pass, Pass), Unknown);
        assert_eq!(compute_local_demo(Pass, Unknown, Pass), Unknown);
    }

    #[test]
    fn limited_trial_requires_experience_complete_and_trial_evidence() {
        assert!(compute_limited_trial_ready(true, true, 33, 33, true));
        assert!(!compute_limited_trial_ready(true, true, 32, 33, true));
        assert!(!compute_limited_trial_ready(true, true, 33, 33, false));
        assert!(!compute_limited_trial_ready(false, true, 33, 33, true));
        assert!(!compute_limited_trial_ready(true, true, 0, 0, true));
    }

    #[test]
    fn production_and_external_gates_require_all_hard_conditions() {
        assert!(compute_production_project_ready(
            true, true, true, true, true, true
        ));
        assert!(!compute_production_project_ready(
            true, true, true, true, true, false
        ));
        assert!(!compute_production_project_ready(
            true, false, true, true, true, true
        ));
        assert!(!compute_production_project_ready(
            true, true, false, true, true, true
        ));
        assert!(!compute_production_project_ready(
            true, true, true, false, true, true
        ));
        assert!(compute_external_ready(true, true));
        assert!(!compute_external_ready(true, false));
        assert!(!compute_external_ready(false, true));
    }

    #[test]
    fn external_material_requires_present_pass_scope_and_binding() {
        use ResultState::*;
        assert_eq!(
            classify_external_material(false, true, true, true, true),
            Unknown
        );
        assert_eq!(
            classify_external_material(true, false, true, true, true),
            Fail
        );
        assert_eq!(
            classify_external_material(true, true, false, true, true),
            Fail
        );
        assert_eq!(
            classify_external_material(true, true, true, false, true),
            Fail
        );
        assert_eq!(
            classify_external_material(true, true, true, true, false),
            Fail
        );
        assert_eq!(
            classify_external_material(true, true, true, true, true),
            Pass
        );
    }

    #[test]
    fn runtime_evidence_requires_scope_binding_and_all_checks() {
        use ResultState::*;
        assert_eq!(
            classify_runtime_evidence(false, true, true, true, true),
            Unknown
        );
        assert_eq!(
            classify_runtime_evidence(true, false, true, true, true),
            Fail
        );
        assert_eq!(
            classify_runtime_evidence(true, true, false, true, true),
            Fail
        );
        assert_eq!(
            classify_runtime_evidence(true, true, true, false, true),
            Fail
        );
        assert_eq!(
            classify_runtime_evidence(true, true, true, true, false),
            Fail
        );
        assert_eq!(
            classify_runtime_evidence(true, true, true, true, true),
            Pass
        );
    }

    #[test]
    fn secret_scan_flags_tokens_and_passes_clean_snapshot() {
        assert!(contains_secret("ghp_abcdefghijklmnopqrstuvwxyz"));
        assert!(contains_secret(concat!("AKIA", "IOSFODNN7EXAMPLE")));
        assert!(contains_secret(concat!("-----BEGIN ", "PRIVATE KEY-----")));
        assert!(!contains_secret(
            "容器端到端实测（探针免凭据、Bearer 判定）"
        ));
        assert!(!contains_secret(
            "{\"status\":\"未就绪\",\"result\":\"unknown\"}"
        ));
    }

    #[test]
    fn p0_hard_gate_matrix_blocks_release_and_review() {
        use ReadinessStatus::*;
        // 全部满足 → released
        assert_eq!(decide_status(true, true, true, true, true, true), Released);
        // 每个生产工程 P0 硬门槛单独缺失（发布清单/CI/产物/changelog/运行期）
        let missing_engine = [
            compute_production_project_ready(true, false, true, true, true, true),
            compute_production_project_ready(true, true, false, true, true, true),
            compute_production_project_ready(true, true, true, false, true, true),
            compute_production_project_ready(true, true, true, true, false, true),
            compute_production_project_ready(true, true, true, true, true, false),
        ];
        for production_project_ready in missing_engine {
            let status = decide_status(true, true, true, true, production_project_ready, true);
            assert_ne!(status, Released);
            assert_ne!(status, ProductionReview);
        }
        // 外部责任（部署签字/第三方）缺一 → 最多停在生产发布复核
        let missing_external = [
            compute_external_ready(false, true),
            compute_external_ready(true, false),
        ];
        for external_ready in missing_external {
            let status = decide_status(true, true, true, true, true, external_ready);
            assert_ne!(status, Released);
            assert_eq!(status, ProductionReview);
        }
        // production P0 未过（绑定/工作树/运行期等）→ 不晋级生产
        let status = decide_status(true, true, false, true, true, true);
        assert_ne!(status, Released);
        assert_ne!(status, ProductionReview);
    }

    #[test]
    fn ci_protection_classification_covers_all_samples() {
        use ResultState::*;
        // 无 required checks → unknown
        assert_eq!(
            classify_ci_protection(false, true, true, true, true),
            Unknown
        );
        // jobs 不可用 → unknown
        assert_eq!(
            classify_ci_protection(true, false, true, true, true),
            Unknown
        );
        // 非 strict → fail
        assert_eq!(classify_ci_protection(true, true, false, true, true), Fail);
        // 未强制管理员 → fail
        assert_eq!(classify_ci_protection(true, true, true, false, true), Fail);
        // required 未全通过 → fail
        assert_eq!(classify_ci_protection(true, true, true, true, false), Fail);
        // 全满足 → pass
        assert_eq!(classify_ci_protection(true, true, true, true, true), Pass);
    }

    #[test]
    fn offline_remote_check_reports_unknown() {
        let (state, _details, _reason) = remote_check("deadbeefdeadbeef", "main", true);
        assert_eq!(state, ResultState::Unknown);
    }

    #[test]
    fn release_check_contract_is_strongly_typed() {
        use ResultState::*;
        // 四态枚举可区分
        assert_eq!(Pass.as_str(), "pass");
        assert_eq!(Fail.as_str(), "fail");
        assert_eq!(Unknown.as_str(), "unknown");
        assert_eq!(Stale.as_str(), "stale");
        // ReleaseCheck 序列化含证据引用与缺证原因
        let value = check("x", Stale, "evidence.json", "项目方", "缺少完整证据");
        assert_eq!(value["check_id"], "x");
        assert_eq!(value["result"], "stale");
        assert_eq!(value["owner"], "项目方");
        assert_eq!(value["evidence"][0]["source"], "repository");
        assert_eq!(value["evidence"][0]["locator"], "evidence.json");
        assert!(!value["reason"].as_str().unwrap().is_empty());
    }

    #[test]
    fn business_risks_cover_injection_samples() {
        use std::collections::BTreeMap;
        let all_pass = |overrides: &[(&str, &str)]| {
            let mut gates: BTreeMap<String, String> = BTreeMap::new();
            for def in super::BUSINESS_RISK_DEFS {
                gates.insert(def.1.to_string(), "pass".to_string());
            }
            for (name, state) in overrides {
                gates.insert((*name).to_string(), (*state).to_string());
            }
            gates
        };
        let ids = |gates: &BTreeMap<String, String>| {
            business_risks(gates)
                .iter()
                .map(|risk| risk["risk_id"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        // 全部通过 → 无业务风险
        assert!(business_risks(&all_pass(&[])).is_empty());
        // guard-e2e fail → Allow 泄漏 / 跨租户 / 审计不可复核
        let guard_fail = ids(&all_pass(&[("guard-e2e", "fail")]));
        assert!(guard_fail.contains(&"RR-P0-ALLOW-LEAK-001".to_string()));
        assert!(guard_fail.contains(&"RR-P0-CROSS-TENANT-001".to_string()));
        assert!(guard_fail.contains(&"RR-P0-AUDIT-TRAIL-001".to_string()));
        // golden fail → 指纹错配
        assert!(
            ids(&all_pass(&[("golden", "fail")])).contains(&"RR-P0-FINGERPRINT-001".to_string())
        );
        // ci fail → CI 绕过
        assert!(ids(&all_pass(&[("ci", "fail")])).contains(&"RR-P0-CI-BYPASS-001".to_string()));
        // runtime fail → 回滚失败
        assert!(ids(&all_pass(&[("production-runtime-readiness", "fail")]))
            .contains(&"RR-P1-ROLLBACK-001".to_string()));
        // 每项风险含 ID/等级/影响范围/责任方/关闭条件/触发证据
        let risk = &business_risks(&all_pass(&[("guard-e2e", "fail")]))[0];
        for key in [
            "risk_id",
            "level",
            "impact_scope",
            "owner",
            "close_condition",
            "trigger",
            "evidence",
        ] {
            assert!(risk.get(key).is_some(), "缺字段 {key}");
        }
        // 业务风险补状态字段（保持 pass→不登记不变）
        for key in ["status", "status_reason", "external_dependency"] {
            assert!(risk.get(key).is_some(), "业务风险缺字段 {key}");
        }
        assert_eq!(risk["status"], "open");
        assert!(!risk["status_reason"].as_str().unwrap().is_empty());
    }

    #[test]
    fn risk_status_as_str_values() {
        assert_eq!(super::RiskStatus::Open.as_str(), "open");
        assert_eq!(super::RiskStatus::Closed.as_str(), "closed");
        assert_eq!(
            super::RiskStatus::PendingExternal.as_str(),
            "pending_external"
        );
    }

    #[test]
    fn fixed_p0_status_and_trial_mapping() {
        assert_eq!(super::fixed_p0_status(true, false).as_str(), "closed");
        assert_eq!(super::fixed_p0_status(false, false).as_str(), "open");
        assert_eq!(
            super::fixed_p0_status(true, true).as_str(),
            "pending_external"
        );
        assert_eq!(super::fixed_p0_status(false, true).as_str(), "open");
        assert_eq!(super::trial_status(true).as_str(), "closed");
        assert_eq!(super::trial_status(false).as_str(), "open");
    }

    #[test]
    fn consistency_violations_cover_released_and_scope() {
        use serde_json::json;
        let prod_open =
            vec![json!({"risk_id":"RR-P0-X","status":"open","impact_scope":["生产服务"]})];
        assert_eq!(
            super::consistency_violations("released", &prod_open),
            vec!["RR-P0-X".to_string()]
        );
        let personal_open =
            vec![json!({"risk_id":"RR-P0-T","status":"open","impact_scope":["个人试用"]})];
        assert!(super::consistency_violations("released", &personal_open).is_empty());
        assert!(super::consistency_violations("未就绪", &prod_open).is_empty());
        let satisfied = vec![
            json!({"risk_id":"RR-P0-C","status":"closed","impact_scope":["生产服务"]}),
            json!({"risk_id":"RR-P0-D","status":"pending_external","impact_scope":["生产服务","外部合规结论"]}),
        ];
        assert!(super::consistency_violations("released", &satisfied).is_empty());
    }
}

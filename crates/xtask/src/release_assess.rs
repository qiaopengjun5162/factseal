use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SCHEMA_VERSION: &str = "1";
const RULE_VERSION: &str = "release-readiness-v1";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResultState {
    Pass,
    Fail,
    Unknown,
    Stale,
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

#[derive(Clone)]
struct TaskProgress {
    source: String,
    done: usize,
    total: usize,
    groups: Vec<Value>,
    state: ResultState,
    reason: Option<String>,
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

fn worktree_dirty() -> bool {
    !git(&["status", "--porcelain"]).is_empty()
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
    let mut groups = Vec::new();
    let mut current: Option<(String, usize, usize)> = None;
    let mut done = 0;
    let mut total = 0;
    let mut malformed = 0;
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            if let Some((name, group_done, group_total)) = current.take() {
                if group_total > 0 {
                    groups.push(json!({"name": name, "done": group_done, "total": group_total, "pct": pct(group_done, group_total)}));
                }
            }
            current = Some((name.trim().into(), 0, 0));
            continue;
        }
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("- [") {
            let bytes = rest.as_bytes();
            if bytes.len() >= 2 && bytes[1] == b']' {
                match bytes[0] {
                    b'x' | b'X' => {
                        done += 1;
                        total += 1;
                        if let Some(group) = current.as_mut() {
                            group.1 += 1;
                            group.2 += 1;
                        }
                    }
                    b' ' => {
                        total += 1;
                        if let Some(group) = current.as_mut() {
                            group.2 += 1;
                        }
                    }
                    _ => malformed += 1,
                }
            }
        }
    }
    if let Some((name, group_done, group_total)) = current {
        if group_total > 0 {
            groups.push(json!({"name": name, "done": group_done, "total": group_total, "pct": pct(group_done, group_total)}));
        }
    }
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
    json!({"check_id": id, "result": state.as_str(), "evidence": [{"source": "repository", "locator": locator}], "owner": owner, "reason": reason})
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
    let start_inputs = input_fingerprints(&root);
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
    let release_state = if release_items.is_empty() {
        ResultState::Unknown
    } else if release_done != release_items.len() {
        ResultState::Fail
    } else {
        ResultState::Pass
    };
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
    let head = git(&["rev-parse", "HEAD"]);
    let evidence_commit = evidence
        .as_ref()
        .and_then(|value| value.get("commit"))
        .and_then(Value::as_str);
    let local_state = if evidence_text.is_err() {
        ResultState::Unknown
    } else if evidence.is_none() {
        ResultState::Fail
    } else if evidence_commit.is_some() && evidence_commit != Some(head.as_str()) {
        ResultState::Stale
    } else if evidence_pass {
        ResultState::Pass
    } else {
        ResultState::Fail
    };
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
    let binding_state = if manifest.is_none() || provenance.is_none() {
        ResultState::Unknown
    } else if manifest_commit != provenance_commit
        || manifest_commit.is_empty()
        || provenance_commit.is_empty()
        || !head.starts_with(manifest_commit)
        || !head.starts_with(provenance_commit)
        || !artifact_digest_match
    {
        ResultState::Stale
    } else {
        ResultState::Pass
    };
    let checks = vec![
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
            ResultState::Unknown,
            "GitHub API",
            "项目方",
            if offline {
                "offline 模式未查询 CI 与分支保护"
            } else {
                "本版本不代替 GitHub API 核验，状态保持 unknown"
            },
        ),
        check(
            "deployer-signoff",
            ResultState::Unknown,
            "docs/DEPLOYER_HARDENING.md",
            "部署方",
            "未发现可核验的部署方签字材料",
        ),
        check(
            "third-party-assessment",
            ResultState::Unknown,
            "third-party assessment record",
            "第三方",
            "未提供授权范围内的第三方复测结论",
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
            if start_dirty {
                ResultState::Fail
            } else {
                ResultState::Pass
            },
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
            if changelog_entry {
                ResultState::Pass
            } else {
                ResultState::Unknown
            },
            "Cargo.toml + CHANGELOG.md",
            "项目方",
            if changelog_entry {
                "存在匹配当前版本的 CHANGELOG 发布条目"
            } else {
                "当前版本或对应 CHANGELOG 发布条目缺失"
            },
        ),
    ];
    let mut risks = Vec::new();
    if binding_state != ResultState::Pass {
        risks.push(json!({"risk_id":"RR-P0-BIND-001","level":"P0 阻断","impact_scope":["生产服务","发布产物"],"owner":"项目方","close_condition":"使用同一候选提交重新生成 evidence、manifest 与 provenance，并核验产物 SHA-256 三方一致","evidence":[{"source":"repository","locator":"evidence.json + deploy/manifest.local.json + proofs/provenance.json"}]}));
    }
    if start_dirty {
        risks.push(json!({"risk_id":"RR-P0-WORKTREE-001","level":"P0 阻断","impact_scope":["发布产物"],"owner":"项目方","close_condition":"在干净工作树和确定的候选提交上重新生成评估快照","evidence":[{"source":"repository","locator":"git status --porcelain"}]}));
    }
    risks.push(json!({"risk_id":"RR-P0-CI-001","level":"P0 阻断","impact_scope":["生产服务"],"owner":"项目方","close_condition":"通过只读 API 核验 required checks、真实 job、strict 和管理员强制状态","evidence":[{"source":"repository","locator":"GitHub API"}]}));
    risks.push(json!({"risk_id":"RR-P0-DEPLOY-001","level":"P0 阻断","impact_scope":["生产服务","外部合规结论"],"owner":"部署方","close_condition":"部署方完成 HIDS/WAF/强口令/集中日志加固并提交适用环境签字记录","evidence":[{"source":"repository","locator":"docs/DEPLOYER_HARDENING.md"}]}));
    risks.push(json!({"risk_id":"RR-P0-AUDIT-001","level":"P0 阻断","impact_scope":["生产服务","外部合规结论"],"owner":"第三方","close_condition":"取得授权范围内第三方等保复测通过结论并绑定候选版本","evidence":[{"source":"repository","locator":"third-party assessment record"}]}));
    let end_head = git(&["rev-parse", "HEAD"]);
    let end_dirty = worktree_dirty();
    let end_inputs = input_fingerprints(&root);
    let consistent =
        start_head == end_head && start_dirty == end_dirty && start_inputs == end_inputs;
    let consistency_state = if consistent {
        ResultState::Pass
    } else {
        ResultState::Stale
    };
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"]);
    let dirty = end_dirty;
    let mut checks = checks;
    let base_status =
        if local_state != ResultState::Pass || binding_state != ResultState::Pass || start_dirty {
            "未就绪"
        } else if experience.done == experience.total && experience.total > 0 {
            "限范围用户试用"
        } else if release_items.len() > 0
            && release_done == release_items.len()
            && [
                "ci-branch-protection",
                "deployer-signoff",
                "third-party-assessment",
            ]
            .iter()
            .all(|id| {
                checks
                    .iter()
                    .any(|item| item["check_id"] == *id && item["result"] == "pass")
            })
        {
            "生产发布复核中"
        } else {
            "本地演示可用"
        };
    let status = if consistent { base_status } else { "未就绪" };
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
        "scope": scope.unwrap_or_else(|| "overview".into()),
        "status": status,
        "tasks": [task_json(&compliance), task_json(&experience)],
        "release": {"done": release_done, "total": release_items.len(), "pct": pct(release_done, release_items.len()), "items": release_items},
        "checks": checks, "risks": risks,
        "limitations": ["CI/分支保护、部署方签字和第三方测评未被本地文件自动证明"],
    });
    let serialized = match serde_json::to_string_pretty(&snapshot) {
        Ok(text) => text + "\n",
        Err(error) => {
            eprintln!("[release-assess][失败] JSON 序列化失败: {error}");
            return ExitCode::FAILURE;
        }
    };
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

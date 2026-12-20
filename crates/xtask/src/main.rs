//! FactSeal 工程工具（Rust）。目标：把 scripts/*.py 的门禁/证据工具逐步以 Rust 重写，
//! 每移植一项与 Python 版对拍（输出/退出码一致）后再切换调用方。
//!
//! 已移植：`file-hygiene`(file_hygiene.py) · `promise-strength`(promise_strength_check.py) ·
//! `deploy-manifest`(deploy_manifest.py)。
//! 说明：registry/blast/provenance 等仍需 TOML/哈希依赖，后续批次补齐。

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::Value;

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

/// 承诺强度/方向标签校验（等价 scripts/promise_strength_check.py）。
fn promise_strength() -> ExitCode {
    let root = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let p_ids: HashSet<String> = fs::read_to_string(root.join("proofs/promises.tsv"))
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
    let strength = root.join("proofs/promise_strength.tsv");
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

/// 部署 manifest 校验（等价 scripts/deploy_manifest.py [--check|--reviewed]）。
fn deploy_manifest(strict: bool) -> ExitCode {
    let root = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let man = std::env::var("DEPLOY_MANIFEST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| root.join("deploy/manifest.local.json"));
    if !man.exists() {
        println!("[manifest][FAIL] 缺 deploy/manifest.local.json");
        return ExitCode::FAILURE;
    }
    let txt = match fs::read_to_string(&man) {
        Ok(t) => t,
        Err(_) => {
            println!("[manifest][FAIL] 读取失败");
            return ExitCode::FAILURE;
        }
    };
    let m: Value = match serde_json::from_str(&txt) {
        Ok(v) => v,
        Err(_) => {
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
    if !root.join(rollback).is_file() {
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("file-hygiene") => file_hygiene(),
        Some("promise-strength") => promise_strength(),
        Some("deploy-manifest") => deploy_manifest(args.iter().any(|a| a == "--reviewed")),
        _ => {
            eprintln!(
                "用法: factseal-xtask <subcommand>\n  当前: file-hygiene | promise-strength | deploy-manifest [--reviewed]"
            );
            ExitCode::from(2)
        }
    }
}

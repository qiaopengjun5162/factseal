//! FactSeal 工程工具（Rust）。目标：把 scripts/*.py 的门禁/证据工具逐步以 Rust 重写，
//! 每移植一项与 Python 版对拍（输出/退出码一致）后再切换调用方。
//!
//! 当前已移植：`file-hygiene`（等价 scripts/file_hygiene.py）。
//! 说明：TOML/YAML 结构解析暂未纳入（Python 版对 .toml/.yaml 做结构解析；当前仓库配置均合法，
//! 故「通过」场景对拍一致；坏配置检测将在引入 toml/yaml 依赖后补齐，避免污染零依赖核心）。

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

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
        if pl.ends_with(".json") && serde_json::from_str::<serde_json::Value>(&data).is_err() {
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("file-hygiene") => file_hygiene(),
        _ => {
            eprintln!("用法: factseal-xtask <subcommand>\n  当前: file-hygiene");
            ExitCode::from(2)
        }
    }
}

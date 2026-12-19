//! 服务层运维 CLI：install(写 MCP 配置) / sign(Ed25519 证据签名) / verify。
//! 用法：
//!   factseal-admin install <path> [exe]
//!   factseal-admin sign    <seed-hex64> <file>
//!   factseal-admin verify  <pub-hex64> <file> <sig-hex128>
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use factseal_service::install::install;
use factseal_service::signing::{verify_hex, EvidenceSigner};

fn parse_seed(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("install") => {
            let Some(path) = args.get(1) else {
                eprintln!("install <path> [exe]");
                return ExitCode::from(2);
            };
            let exe = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| "factseal".to_string());
            match install(Path::new(path), &exe) {
                Ok(r) => {
                    println!(
                        "installed {}  created={} added={} backup={:?}",
                        r.path, r.created, r.added, r.backup
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("install 失败: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("sign") => {
            let (Some(seed_hex), Some(path)) = (args.get(1), args.get(2)) else {
                eprintln!("sign <seed-hex64> <file>");
                return ExitCode::from(2);
            };
            let Some(seed) = parse_seed(seed_hex) else {
                eprintln!("seed 需 64 位 hex（32 字节）");
                return ExitCode::from(2);
            };
            let data = match fs::read(path) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("读文件失败: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let s = EvidenceSigner::from_seed(seed);
            println!("pubkey {}", s.public_key_hex());
            println!("signature {}", s.sign_hex(&data));
            ExitCode::SUCCESS
        }
        Some("verify") => {
            let (Some(pub_hex), Some(path), Some(sig_hex)) =
                (args.get(1), args.get(2), args.get(3))
            else {
                eprintln!("verify <pub-hex64> <file> <sig-hex128>");
                return ExitCode::from(2);
            };
            let data = match fs::read(path) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("读文件失败: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if verify_hex(pub_hex, &data, sig_hex) {
                println!("OK 签名有效");
                ExitCode::SUCCESS
            } else {
                println!("INVALID 签名无效");
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!(
                "用法: install <path> [exe] | sign <seed> <file> | verify <pub> <file> <sig>"
            );
            ExitCode::from(2)
        }
    }
}

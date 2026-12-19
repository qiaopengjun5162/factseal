//! 一键安装（借鉴 avakill `setup` / laya-guard `install`）：把 factseal 的 MCP 配置
//! 写入目标配置文件；**文件已存在则先备份、再合并 `mcpServers`**，不覆盖用户的其它 server。

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

/// 生成 factseal 的 MCP 配置片段。
pub fn mcp_config(exe: &str) -> Value {
    json!({ "mcpServers": { "factseal-gate": { "command": exe, "args": ["mcp"] } } })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub path: String,
    pub created: bool,
    pub backup: Option<String>,
    pub added: bool,
}

fn unique_ts() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// 安装/合并 MCP 配置到 `path`。
pub fn install(path: &Path, exe: &str) -> Result<InstallReport, String> {
    let entry = mcp_config(exe);
    if path.exists() {
        let text = fs::read_to_string(path).map_err(|e| format!("读文件失败: {e}"))?;
        let mut v: Value =
            serde_json::from_str(&text).map_err(|e| format!("现有文件不是合法 JSON: {e}"))?;

        // 备份
        let bak = format!("{}.bak.{}", path.display(), unique_ts());
        fs::copy(path, &bak).map_err(|e| format!("备份失败: {e}"))?;

        let root = v.as_object_mut().ok_or("顶层不是 JSON 对象")?;
        let servers = root.entry("mcpServers").or_insert_with(|| json!({}));
        let smap = servers.as_object_mut().ok_or("mcpServers 不是对象")?;
        let mut added = false;
        if !smap.contains_key("factseal-gate") {
            smap.insert(
                "factseal-gate".into(),
                entry["mcpServers"]["factseal-gate"].clone(),
            );
            added = true;
        }
        let pretty = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
        fs::write(path, pretty).map_err(|e| format!("写文件失败: {e}"))?;
        Ok(InstallReport {
            path: path.display().to_string(),
            created: false,
            backup: Some(bak),
            added,
        })
    } else {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("建目录失败: {e}"))?;
            }
        }
        let pretty = serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?;
        fs::write(path, pretty).map_err(|e| format!("写文件失败: {e}"))?;
        Ok(InstallReport {
            path: path.display().to_string(),
            created: true,
            backup: None,
            added: true,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use std::path::PathBuf;

    static INSTALL_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    fn temp_path() -> PathBuf {
        let c = INSTALL_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let p = std::env::temp_dir().join(format!(
            "factseal_install_{}_{}_{}.json",
            std::process::id(),
            unique_ts(),
            c
        ));
        let _ = std::fs::remove_file(&p); // 防御：清掉可能残留的同名文件
        p
    }

    #[test]
    fn creates_new_config() {
        let p = temp_path();
        let r = install(&p, "/abs/factseal").unwrap();
        assert!(r.created && r.added);
        let v: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["factseal-gate"]["command"], "/abs/factseal");
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn merges_and_backs_up_existing() {
        let p = temp_path();
        fs::write(&p, r#"{"mcpServers":{"other":{"command":"x","args":[]}}}"#).unwrap();
        let r = install(&p, "/abs/factseal").unwrap();
        assert!(!r.created && r.added);
        assert!(r.backup.is_some());
        let v: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        assert!(v["mcpServers"]["other"].is_object());
        assert!(v["mcpServers"]["factseal-gate"].is_object());
        if let Some(b) = r.backup {
            let _ = fs::remove_file(b);
        }
        let _ = fs::remove_file(&p);
    }
}

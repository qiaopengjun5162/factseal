//! factseal SDK（9.4）：强类型 HTTP 客户端封装。传输层抽象为 `Transport`（可注入 mock），
//! 默认提供**零外部依赖**的 std HTTP/1.1 传输（仅 `http://`，适合本地/内网）。
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// 响应体读取上限（防不可信服务端无限流 OOM）。
const MAX_RESP_BYTES: u64 = 8 * 1024 * 1024;

fn safe_key(key: &str) -> Result<(), SdkError> {
    let ok = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if ok {
        Ok(())
    } else {
        Err(SdkError::Transport(format!(
            "非法配置 key（仅 [A-Za-z0-9_.-]）：{key}"
        )))
    }
}

#[derive(Debug)]
pub enum SdkError {
    Transport(String),
    Status(u16, String),
    Parse(String),
}

impl std::fmt::Display for SdkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SdkError::Transport(e) => write!(f, "transport: {e}"),
            SdkError::Status(c, b) => write!(f, "http {c}: {b}"),
            SdkError::Parse(e) => write!(f, "parse: {e}"),
        }
    }
}
impl std::error::Error for SdkError {}

#[derive(Debug, Clone, Serialize)]
pub struct DecideRequest {
    pub op_type: String,
    pub amount_cents: i64,
    pub contains_pii: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DecideResponse {
    pub verdict: String,
    pub decision: String,
    pub seal: String,
    pub receipt: String,
}

/// 传输抽象：返回 (HTTP 状态码, 响应体)。
pub trait Transport {
    fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: Option<&str>,
    ) -> Result<(u16, String), SdkError>;
}

pub struct SdkClient<T: Transport> {
    transport: T,
    base: String,
    tenant: String,
    user: String,
}

impl<T: Transport> SdkClient<T> {
    pub fn new(
        transport: T,
        base: impl Into<String>,
        tenant: impl Into<String>,
        user: impl Into<String>,
    ) -> Self {
        Self {
            transport,
            base: base.into(),
            tenant: tenant.into(),
            user: user.into(),
        }
    }

    fn headers(&self) -> Vec<(String, String)> {
        vec![
            ("content-type".to_string(), "application/json".to_string()),
            ("x-tenant".to_string(), self.tenant.clone()),
            ("x-user".to_string(), self.user.clone()),
        ]
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base.trim_end_matches('/'), path)
    }

    fn parse(resp: String) -> Result<serde_json::Value, SdkError> {
        serde_json::from_str(&resp).map_err(|e| SdkError::Parse(e.to_string()))
    }

    pub fn decide(&self, req: &DecideRequest) -> Result<DecideResponse, SdkError> {
        let body = serde_json::to_string(req).map_err(|e| SdkError::Parse(e.to_string()))?;
        let (code, resp) = self.transport.request(
            "POST",
            &self.url("/v1/decide"),
            &self.headers(),
            Some(&body),
        )?;
        if code != 200 {
            return Err(SdkError::Status(code, resp));
        }
        serde_json::from_str(&resp).map_err(|e| SdkError::Parse(e.to_string()))
    }

    pub fn audit(&self) -> Result<serde_json::Value, SdkError> {
        let (code, resp) =
            self.transport
                .request("GET", &self.url("/v1/audit"), &self.headers(), None)?;
        if code != 200 {
            return Err(SdkError::Status(code, resp));
        }
        Self::parse(resp)
    }

    pub fn get_config(&self, key: &str) -> Result<serde_json::Value, SdkError> {
        safe_key(key)?;
        let (code, resp) = self.transport.request(
            "GET",
            &self.url(&format!("/v1/config/{key}")),
            &self.headers(),
            None,
        )?;
        if code != 200 {
            return Err(SdkError::Status(code, resp));
        }
        Self::parse(resp)
    }

    pub fn put_config(&self, key: &str, value: &str) -> Result<serde_json::Value, SdkError> {
        safe_key(key)?;
        let body = serde_json::json!({ "value": value }).to_string();
        let (code, resp) = self.transport.request(
            "PUT",
            &self.url(&format!("/v1/config/{key}")),
            &self.headers(),
            Some(&body),
        )?;
        if code != 200 {
            return Err(SdkError::Status(code, resp));
        }
        Self::parse(resp)
    }
}

/// 零依赖 std HTTP/1.1 传输（仅 `http://`）。
pub struct StdHttpTransport;

impl StdHttpTransport {
    pub fn new() -> Self {
        StdHttpTransport
    }
}
impl Default for StdHttpTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for StdHttpTransport {
    fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: Option<&str>,
    ) -> Result<(u16, String), SdkError> {
        use std::io::{Read, Write};
        let rest = url
            .strip_prefix("http://")
            .ok_or_else(|| SdkError::Transport("仅支持 http://".to_string()))?;
        let (hostport, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let mut stream = std::net::TcpStream::connect(hostport)
            .map_err(|e| SdkError::Transport(e.to_string()))?;
        let mut req =
            format!("{method} {path} HTTP/1.1\r\nHost: {hostport}\r\nConnection: close\r\n");
        for (k, v) in headers {
            if v.contains('\r') || v.contains('\n') {
                return Err(SdkError::Transport("非法头部值（含 CR/LF）".to_string()));
            }
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        let b = body.unwrap_or("");
        req.push_str(&format!("Content-Length: {}\r\n\r\n{}", b.len(), b));
        stream
            .write_all(req.as_bytes())
            .map_err(|e| SdkError::Transport(e.to_string()))?;
        let mut buf = Vec::new();
        let mut limited = stream.take(MAX_RESP_BYTES);
        limited
            .read_to_end(&mut buf)
            .map_err(|e| SdkError::Transport(e.to_string()))?;
        let text = String::from_utf8_lossy(&buf).to_string();
        let (head, resp_body) = text
            .split_once("\r\n\r\n")
            .ok_or_else(|| SdkError::Transport("响应缺少分隔".to_string()))?;
        let status_line = head
            .lines()
            .next()
            .ok_or_else(|| SdkError::Transport("无状态行".to_string()))?;
        let code = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| SdkError::Transport("状态码解析失败".to_string()))?;
        Ok((code, resp_body.to_string()))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Clone)]
    struct MockTransport {
        code: u16,
        resp: String,
        seen: Arc<Mutex<Vec<(String, String, String)>>>,
    }

    impl Transport for MockTransport {
        fn request(
            &self,
            method: &str,
            url: &str,
            _headers: &[(String, String)],
            body: Option<&str>,
        ) -> Result<(u16, String), SdkError> {
            self.seen.borrow_mut_push(method, url, body);
            Ok((self.code, self.resp.clone()))
        }
    }

    impl MockTransport {
        #[allow(clippy::type_complexity)]
        fn new(code: u16, resp: &str) -> (Self, Arc<Mutex<Vec<(String, String, String)>>>) {
            let seen = Arc::new(Mutex::new(Vec::new()));
            (
                Self {
                    code,
                    resp: resp.to_string(),
                    seen: seen.clone(),
                },
                seen,
            )
        }
    }

    // 便捷将记录写入共享 Vec
    trait SeenExt {
        fn borrow_mut_push(&self, method: &str, url: &str, body: Option<&str>);
    }
    impl SeenExt for Arc<Mutex<Vec<(String, String, String)>>> {
        fn borrow_mut_push(&self, method: &str, url: &str, body: Option<&str>) {
            self.lock().unwrap().push((
                method.to_string(),
                url.to_string(),
                body.unwrap_or("").to_string(),
            ));
        }
    }

    #[test]
    fn decide_builds_path_and_parses() {
        let (m, seen) = MockTransport::new(
            200,
            r#"{"verdict":"allow","decision":"ALLOW","seal":"v1:x","receipt":"{}"}"#,
        );
        let c = SdkClient::new(m, "http://h:1", "default", "alice");
        let r = c
            .decide(&DecideRequest {
                op_type: "refund".into(),
                amount_cents: 100,
                contains_pii: false,
            })
            .unwrap();
        assert_eq!(r.verdict, "allow");
        let rec = seen.lock().unwrap();
        assert_eq!(rec[0].0, "POST");
        assert!(rec[0].1.ends_with("/v1/decide"));
        assert!(rec[0].2.contains("refund"));
    }

    #[test]
    fn non_200_returns_status_error() {
        let (m, _seen) = MockTransport::new(503, "unavailable");
        let c = SdkClient::new(m, "http://h:1", "default", "alice");
        let r = c.decide(&DecideRequest {
            op_type: "refund".into(),
            amount_cents: 1,
            contains_pii: false,
        });
        assert!(matches!(r, Err(SdkError::Status(503, _))));
    }

    #[test]
    fn put_config_serializes_value() {
        let (m, seen) = MockTransport::new(200, r#"{"key":"k","version":1,"value":"v"}"#);
        let c = SdkClient::new(m, "http://h:1/", "default", "alice");
        let v = c.put_config("k", "v").unwrap();
        assert_eq!(v["version"], 1);
        let rec = seen.lock().unwrap();
        assert_eq!(rec[0].0, "PUT");
        assert!(rec[0].1.ends_with("/v1/config/k"));
        assert!(rec[0].2.contains("\"value\":\"v\""));
    }
}

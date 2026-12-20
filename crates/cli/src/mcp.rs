//! 极简 MCP server（stdio，newline-delimited JSON-RPC 2.0）——零依赖。
//! 暴露 tool `gate_decide`：AI 动手前先问闸门，返回 放行/拦截/待复核 + 封签。
//! 被拦截时 isError=true，AI 工具侧据此拒绝执行（事中拦截、不问即拒）。

use std::io::{self, BufRead, Write};

use factseal_core::gate::{decide, Decision, OpKind, OperationRequest};
use factseal_evidence::seal;

#[derive(Debug, Clone)]
enum J {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

/// 解析深度上限（防不可信 stdin 深层嵌套导致栈溢出）。
const MAX_PARSE_DEPTH: usize = 128;
/// 单条字符串长度上限（防不可信输入超长字符串耗尽内存）。
const MAX_STR_LEN: usize = 1 << 20;

struct P<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}

impl<'a> P<'a> {
    fn new(s: &'a str) -> Self {
        P {
            b: s.as_bytes(),
            i: 0,
            depth: 0,
        }
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Option<J> {
        if self.depth >= MAX_PARSE_DEPTH {
            return None;
        }
        self.depth += 1;
        let r = self.parse_inner();
        self.depth -= 1;
        r
    }
    fn parse_inner(&mut self) -> Option<J> {
        self.ws();
        if self.i >= self.b.len() {
            return None;
        }
        match self.b[self.i] {
            b'{' => self.obj(),
            b'[' => self.arr(),
            b'"' => self.str().map(J::Str),
            b't' => {
                self.lit("true")?;
                Some(J::Bool(true))
            }
            b'f' => {
                self.lit("false")?;
                Some(J::Bool(false))
            }
            b'n' => {
                self.lit("null")?;
                Some(J::Null)
            }
            _ => self.num(),
        }
    }
    fn lit(&mut self, s: &str) -> Option<()> {
        if self.b[self.i..].starts_with(s.as_bytes()) {
            self.i += s.len();
            Some(())
        } else {
            None
        }
    }
    fn str(&mut self) -> Option<String> {
        self.i += 1;
        let mut bytes = Vec::new();
        while self.i < self.b.len() {
            if bytes.len() > MAX_STR_LEN {
                return None;
            }
            let c = self.b[self.i];
            if c == b'"' {
                self.i += 1;
                return String::from_utf8(bytes).ok();
            } else if c == b'\\' {
                self.i += 1;
                if self.i >= self.b.len() {
                    return None;
                }
                let e = self.b[self.i];
                match e {
                    b'"' => bytes.push(b'"'),
                    b'\\' => bytes.push(b'\\'),
                    b'/' => bytes.push(b'/'),
                    b'n' => bytes.push(b'\n'),
                    b't' => bytes.push(b'\t'),
                    b'r' => bytes.push(b'\r'),
                    b'b' => bytes.push(0x08),
                    b'f' => bytes.push(0x0c),
                    b'u' => {
                        // \uXXXX：解析 4 位十六进制为字符，避免转义绕过规则匹配
                        if self.i + 4 >= self.b.len() {
                            return None;
                        }
                        let hex = std::str::from_utf8(&self.b[self.i + 1..self.i + 5]).ok()?;
                        let cp = u32::from_str_radix(hex, 16).ok()?;
                        let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                        let mut buf = [0u8; 4];
                        bytes.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        self.i += 4;
                    }
                    other => bytes.push(other),
                }
                self.i += 1;
            } else {
                bytes.push(c);
                self.i += 1;
            }
        }
        None
    }
    fn num(&mut self) -> Option<J> {
        let s = self.i;
        if self.i < self.b.len() && self.b[self.i] == b'-' {
            self.i += 1;
        }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.b[s..self.i]).ok()?;
        t.parse::<i64>().ok().map(J::Num)
    }
    fn arr(&mut self) -> Option<J> {
        self.i += 1;
        let mut v = vec![];
        self.ws();
        if self.i < self.b.len() && self.b[self.i] == b']' {
            self.i += 1;
            return Some(J::Arr(v));
        }
        loop {
            v.push(self.parse()?);
            self.ws();
            if self.i >= self.b.len() {
                return None;
            }
            match self.b[self.i] {
                b',' => self.i += 1,
                b']' => {
                    self.i += 1;
                    return Some(J::Arr(v));
                }
                _ => return None,
            }
        }
    }
    fn obj(&mut self) -> Option<J> {
        self.i += 1;
        let mut v = vec![];
        self.ws();
        if self.i < self.b.len() && self.b[self.i] == b'}' {
            self.i += 1;
            return Some(J::Obj(v));
        }
        loop {
            self.ws();
            let k = self.str()?;
            self.ws();
            if self.i >= self.b.len() || self.b[self.i] != b':' {
                return None;
            }
            self.i += 1;
            let val = self.parse()?;
            v.push((k, val));
            self.ws();
            if self.i >= self.b.len() {
                return None;
            }
            match self.b[self.i] {
                b',' => self.i += 1,
                b'}' => {
                    self.i += 1;
                    return Some(J::Obj(v));
                }
                _ => return None,
            }
        }
    }
}

fn get<'a>(o: &'a J, key: &str) -> Option<&'a J> {
    if let J::Obj(m) = o {
        m.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    } else {
        None
    }
}

fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            _ => {
                let u = c as u32;
                if u < 0x20 {
                    o.push_str(&format!("\\u{:04x}", u));
                } else {
                    o.push(c);
                }
            }
        }
    }
    o.push('"');
    o
}

fn id_json(id: &Option<J>) -> String {
    match id {
        Some(J::Num(n)) => n.to_string(),
        Some(J::Str(s)) => jstr(s),
        _ => "null".into(),
    }
}

fn handle_gate_call(req: &J, id: &Option<J>) -> String {
    let args = get(req, "params").and_then(|p| get(p, "arguments"));
    let (op_type, amount, pii) = if let Some(a) = args {
        let t = get(a, "op_type")
            .and_then(|v| {
                if let J::Str(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| "other".into());
        let am = get(a, "amount_cents")
            .and_then(|v| if let J::Num(n) = v { Some(*n) } else { None })
            .unwrap_or(0);
        let pi = get(a, "contains_pii")
            .and_then(|v| if let J::Bool(b) = v { Some(*b) } else { None })
            .unwrap_or(false);
        (t, am, pi)
    } else {
        ("other".into(), 0, false)
    };
    let op = OperationRequest {
        kind: OpKind::from_str(&op_type),
        amount_cents: amount,
        contains_pii: pii,
        channel: "mcp".into(),
    };
    let d = decide(&op);
    let canon = factseal_core::gate::canonical_op(&op);
    let s = seal(canon.as_bytes()).0;
    let text = format!(
        "{} | seal={}:{}\n收据 Receipt — 已机械验证[内核确定·Kani total·Lean 对账·封签可复算] | 依赖假设[规则由人给出·钩子被调用] | 不覆盖[规则现实正确性·工具链 bug]",
        d, factseal_evidence::SEAL_ALGO_V1, s
    );
    // fail-closed：非 Allow（含 Block 与 Review）一律 isError=true，阻止 AI 继续执行，交人工复核。
    let blocked = !matches!(d, Decision::Allow);
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":{}}}}}",
        id_json(id),
        jstr(&text),
        blocked
    )
}

fn tools_json() -> &'static str {
    r#"[{"name":"gate_decide","description":"执行前合规判定：放行/拦截/待复核","inputSchema":{"type":"object","properties":{"op_type":{"type":"string"},"amount_cents":{"type":"integer"},"contains_pii":{"type":"boolean"}}}},{"name":"guard_cmd","description":"危险 shell 命令检测（命令链拆分/语义解析）","inputSchema":{"type":"object","properties":{"command":{"type":"string"}}}},{"name":"guard_flow","description":"跨工具数据流检测（读敏感->外发拦截）","inputSchema":{"type":"object","properties":{"steps":{"type":"array","items":{"type":"string"}}}}},{"name":"guard_file","description":"敏感文件路径保护（.env/.ssh/.git/hooks）","inputSchema":{"type":"object","properties":{"action":{"type":"string"},"path":{"type":"string"}}}},{"name":"gate_receipt","description":"结构化判定收据(JSON)","inputSchema":{"type":"object","properties":{"op_type":{"type":"string"},"amount_cents":{"type":"integer"},"contains_pii":{"type":"boolean"}}}}]"#
}

fn arg_str(o: &J, key: &str) -> String {
    get(o, key)
        .and_then(|v| {
            if let J::Str(s) = v {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_default()
}
fn arg_strs(o: &J, key: &str) -> Vec<String> {
    match get(o, key) {
        Some(J::Arr(a)) => a
            .iter()
            .filter_map(|v| {
                if let J::Str(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .collect(),
        _ => vec![],
    }
}

fn mk_result(id: &Option<J>, text: &str, is_error: bool) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":{}}}}}",
        id_json(id),
        jstr(text),
        is_error
    )
}

fn cmd_text(v: &factseal_core::cmdguard::CmdVerdict) -> String {
    use factseal_core::cmdguard::CmdVerdict::*;
    match v {
        Allow => "ALLOW".into(),
        Review(r) => format!("REVIEW: {r}"),
        Block(r) => format!("BLOCK: {r}"),
    }
}
fn flow_text(v: &factseal_core::flowguard::FlowVerdict) -> String {
    match v {
        factseal_core::flowguard::FlowVerdict::Allow => "ALLOW".into(),
        factseal_core::flowguard::FlowVerdict::Block(r) => format!("BLOCK: {r}"),
    }
}

/// 工具分发：gate_decide / guard_cmd / guard_flow / guard_file。
fn handle_call(req: &J, id: &Option<J>) -> String {
    let params = get(req, "params");
    let name = params
        .and_then(|p| get(p, "name"))
        .and_then(|n| {
            if let J::Str(s) = n {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_default();
    let args = params.and_then(|p| get(p, "arguments"));
    match name.as_str() {
        "gate_decide" => handle_gate_call(req, id),
        "guard_cmd" => {
            let cmd = args.map(|a| arg_str(a, "command")).unwrap_or_default();
            let v = factseal_core::cmdguard::check(&cmd);
            mk_result(id, &format!("CMD: {cmd}\n{}", cmd_text(&v)), v.is_block())
        }
        "guard_flow" => {
            let steps: Vec<factseal_core::flowguard::Step> = args
                .map(|a| arg_strs(a, "steps"))
                .unwrap_or_default()
                .iter()
                .map(|s| factseal_core::flowguard::Step::parse(s))
                .collect();
            let v = factseal_core::flowguard::check(&steps);
            mk_result(
                id,
                &flow_text(&v),
                matches!(v, factseal_core::flowguard::FlowVerdict::Block(_)),
            )
        }
        "gate_receipt" => {
            let op_type = args
                .map(|a| arg_str(a, "op_type"))
                .unwrap_or_else(|| "other".into());
            let amount = args
                .and_then(|a| get(a, "amount_cents"))
                .and_then(|v| if let J::Num(n) = v { Some(*n) } else { None })
                .unwrap_or(0);
            let pii = args
                .and_then(|a| get(a, "contains_pii"))
                .and_then(|v| if let J::Bool(b) = v { Some(*b) } else { None })
                .unwrap_or(false);
            let op = factseal_core::gate::OperationRequest {
                kind: factseal_core::gate::OpKind::from_str(&op_type),
                amount_cents: amount,
                contains_pii: pii,
                channel: "mcp".into(),
            };
            let canon = factseal_core::gate::canonical_op(&op);
            let s = seal(canon.as_bytes()).0;
            let d = factseal_core::gate::decide(&op);
            let tag = factseal_core::receipt::decision_tag(&d);
            let j = factseal_core::receipt::receipt_json(
                &op,
                factseal_evidence::SEAL_ALGO_V1,
                &s,
                tag,
                &d.to_string(),
            );
            mk_result(id, &j, matches!(d, factseal_core::gate::Decision::Block(_)))
        }
        "guard_file" => {
            let action = args.map(|a| arg_str(a, "action")).unwrap_or_default();
            let path = args.map(|a| arg_str(a, "path")).unwrap_or_default();
            let v = factseal_core::cmdguard::check_file(&action, &path);
            mk_result(
                id,
                &format!("FILE {action} {path}\n{}", cmd_text(&v)),
                v.is_block(),
            )
        }
        _ => mk_result(id, &format!("未知工具: {name}"), true),
    }
}

/// 启动 MCP stdio server：逐行读 JSON-RPC，逐行回。
pub fn serve() {
    let stdin = io::stdin();
    let mut out = io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut p = P::new(line);
        let Some(req) = p.parse() else { continue };
        let id = get(&req, "id").cloned();
        let method = get(&req, "method")
            .and_then(|m| {
                if let J::Str(s) = m {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default();
        let resp = match method.as_str() {
            "initialize" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"factseal-gate\",\"version\":\"0.1.0\"}}}}}}",
                id_json(&id)
            ),
            "tools/list" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":{}}}}}",
                id_json(&id),
                tools_json()
            ),
            "tools/call" => handle_call(&req, &id),
            "notifications/initialized" => continue,
            _ => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"method not found\"}}}}",
                id_json(&id)
            ),
        };
        writeln!(out, "{resp}").ok();
        out.flush().ok();
    }
}

#[cfg(test)]
mod security_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn deep_json_rejected() {
        let deep = "[".repeat(200);
        let mut p = P::new(&deep);
        assert!(p.parse().is_none());
    }

    #[test]
    fn jstr_escapes_control() {
        let s = jstr("a\u{1}b");
        assert!(s.contains("\\u0001"));
    }
}

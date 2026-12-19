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

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> P<'a> {
    fn new(s: &'a str) -> Self {
        P { b: s.as_bytes(), i: 0 }
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Option<J> {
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
        let mut o = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            if c == b'"' {
                self.i += 1;
                return Some(o);
            } else if c == b'\\' {
                self.i += 1;
                if self.i >= self.b.len() {
                    return None;
                }
                let e = self.b[self.i];
                o.push(match e {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'n' => '\n',
                    b't' => '\t',
                    b'r' => '\r',
                    _ => e as char,
                });
                self.i += 1;
            } else {
                o.push(c as char);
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
            _ => o.push(c),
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

fn handle_call(req: &J, id: &Option<J>) -> String {
    let args = get(req, "params").and_then(|p| get(p, "arguments"));
    let (op_type, amount, pii) = if let Some(a) = args {
        let t = get(a, "op_type")
            .and_then(|v| if let J::Str(s) = v { Some(s.clone()) } else { None })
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
    let blocked = matches!(d, Decision::Block(_));
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":{}}}}}",
        id_json(id),
        jstr(&text),
        blocked
    )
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
            .and_then(|m| if let J::Str(s) = m { Some(s.clone()) } else { None })
            .unwrap_or_default();
        let resp = match method.as_str() {
            "initialize" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"factseal-gate\",\"version\":\"0.1.0\"}}}}}}",
                id_json(&id)
            ),
            "tools/list" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{{\"name\":\"gate_decide\",\"description\":\"执行前合规判定：放行/拦截/待复核\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"op_type\":{{\"type\":\"string\"}},\"amount_cents\":{{\"type\":\"integer\"}},\"contains_pii\":{{\"type\":\"boolean\"}}}}}}}}]}}}}",
                id_json(&id)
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

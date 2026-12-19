# 可复制骨架

> 以下为最小骨架，按项目改造。金额单位统一为「分」(i64)。

## 判定内核 + 三态
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind { Refund, Export, DbDelete, DeviceCmd, Other }
impl OpKind {
    pub fn from_str(s: &str) -> OpKind { match s { "refund"=>Self::Refund,"export"=>Self::Export,"db_delete"=>Self::DbDelete,"device_cmd"=>Self::DeviceCmd,_=>Self::Other } }
    pub fn as_str(&self) -> &'static str { match self { Self::Refund=>"refund",Self::Export=>"export",Self::DbDelete=>"db_delete",Self::DeviceCmd=>"device_cmd",Self::Other=>"other" } }
}
pub struct OperationRequest { pub kind: OpKind, pub amount_cents: i64, pub contains_pii: bool, pub channel: String }
pub enum Decision { Allow, Block(String), Review(String) }

pub const DEFAULT_REFUND_CAP_CENTS: i64 = 1_000_000;
pub fn decide_code(kind: OpKind, amount_cents: i64, pii: bool, cap: i64) -> u8 {
    if matches!(kind, OpKind::Refund) && amount_cents > cap { 1 }
    else if matches!(kind, OpKind::Export) && pii { 1 }
    else if matches!(kind, OpKind::Other) { 2 }
    else { 0 }
}
pub fn decide(op: &OperationRequest) -> Decision {
    match decide_code(op.kind, op.amount_cents, op.contains_pii, DEFAULT_REFUND_CAP_CENTS) {
        1 => Decision::Block("<reason>".into()),
        2 => Decision::Review("<reason>".into()),
        _ => Decision::Allow,
    }
}
```

## canonical 封签（唯一权威 + 版本化）
```rust
pub fn canonical_op(op: &OperationRequest) -> String {
    format!("factseal-gate/v1|op={}|amount_cents={}|pii={}", op.kind.as_str(), op.amount_cents, u8::from(op.contains_pii))
}
// evidence 侧
pub const SEAL_ALGO_V1: &str = "v1";
pub fn verify_tagged(algo: Option<&str>, recorded: &str, bytes: &[u8]) -> Result<bool, String> {
    match algo.unwrap_or(SEAL_ALGO_V1) {
        SEAL_ALGO_V1 => Ok(seal(bytes) == recorded),
        other => Err(format!("封签算法 `{other}` 无法识别")),
    }
}
```

## 追加式审计链（借鉴 yucun）
```rust
pub struct AuditEntry { pub seq: u32, pub prev_seal: String, pub action: String, pub seal: String }
// append: seq=len+1, prev=last.seal 或 GENESIS, seal=sha256(seq|prev|action)
// verify: seq 连续 + prev 相接 + seal 自洽，返回首个断点
```

## MCP stdio（newline JSON-RPC）骨架
```rust
// 读 stdin 每行 → parse → 按 method 分发：
//  "initialize"  → {protocolVersion,capabilities:{tools:{}},serverInfo}
//  "tools/list"  → {tools:[{name:"gate_decide",inputSchema:{...}}]}
//  "tools/call"  → 取 params.arguments → decide → {content:[{type:"text",text}],isError: Block}
//  "notifications/initialized" → continue（不回）
// 每行写回一条 JSON；需自带极简 JSON 解析（零依赖）
```

## WASM C ABI 导出
```rust
#[no_mangle]
pub extern "C" fn gate_decide_code(kind: u8, amount_cents: i64, contains_pii: i32) -> i32 {
    decide_code(kind_of(kind), amount_cents, contains_pii != 0, DEFAULT_REFUND_CAP_CENTS) as i32
}
// JS: const code = instance.exports.gate_decide_code(0, 5000000n, 0); // i64 用 BigInt
```

## 三端一致 e2e（node）
- 对每 case：跑 CLI decide、跑 MCP tools/call、JS 用同格式 canonical 算 SHA-256，断言 **判定一致 + 封签三方一致**。

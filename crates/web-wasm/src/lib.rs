//! Web(WASM) 判定内核导出：把纯判定 decide_code 以 C ABI 暴露给浏览器。
//! 零依赖（只用 factseal-core），与 CLI/MCP 共用同一份 Rust 核心，保证三端同判定。

#![forbid(unsafe_code)]

#![forbid(unsafe_code)]

use factseal_core::gate::{decide_code, OpKind, DEFAULT_REFUND_CAP_CENTS};

fn kind_of(k: u8) -> OpKind {
    match k % 5 {
        0 => OpKind::Refund,
        1 => OpKind::Export,
        2 => OpKind::DbDelete,
        3 => OpKind::DeviceCmd,
        _ => OpKind::Other,
    }
}

/// 返回 0=allow 1=block 2=review。kind: 0退款 1导出 2删库 3设备指令 4其他。
#[no_mangle]
pub extern "C" fn gate_decide_code(kind: u8, amount_cents: i64, contains_pii: i32) -> i32 {
    if amount_cents < 0 {
        return 2; // 负金额 -> 待人工复核，与 CLI/MCP 门面一致
    }
    decide_code(
        kind_of(kind),
        amount_cents,
        contains_pii != 0,
        DEFAULT_REFUND_CAP_CENTS,
    ) as i32
}

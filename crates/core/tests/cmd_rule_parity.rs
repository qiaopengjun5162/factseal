//! 事实维度穷举对账（10.2/10.3 / assay）：读 `lean/cmd_parity.csv`（由 `lake exe cmdparity`
//! 生成，2^4=16 全组合，仅调用规格 `verdictOf`），做形状校验（表头/16 行）并用 Rust 逐行重算比对。
//! 为不破坏既有 50 行 op-parity 契约，本维度使用独立 CSV。
use std::path::PathBuf;

/// Rust 镜像：任一危险事实命中即 block，否则 allow（与 Lean `verdictOf` 的 block/allow 投影一致）。
fn mirror(a: bool, b: bool, c: bool, d: bool) -> &'static str {
    if a || b || c || d {
        "block"
    } else {
        "allow"
    }
}

#[test]
fn cmd_facts_parity() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lean/cmd_parity.csv");
    let txt = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "缺对账表 {}：先 `cd lean && lake exe cmdparity > cmd_parity.csv`（{e}）",
            path.display()
        )
    });
    let mut lines = txt.lines();
    assert_eq!(
        lines.next(),
        Some("catastrophic_rm,pipe_to_shell,secret_read,git_destructive,verdict"),
        "表头不符"
    );
    let mut n = 0;
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split(',').collect();
        assert_eq!(cols.len(), 5, "行形状不符: {line}");
        let (a, b, c, d) = (
            cols[0] == "true",
            cols[1] == "true",
            cols[2] == "true",
            cols[3] == "true",
        );
        assert_eq!(cols[4], mirror(a, b, c, d), "verdict 与规格不一致: {line}");
        n += 1;
    }
    assert_eq!(n, 16, "事实维度应为 2^4=16 组合");
}

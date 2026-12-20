//! 数据化规则扩展（13.1/13.4）验证：check_with_rules 叠加 data 规则取最坏，坏数据 fail-closed。
use factseal_core::cmdguard::{check_with_rules, CmdVerdict};
use factseal_core::rules::{parse_rules, RuleVerdict};

#[test]
fn data_rule_extends_and_blocks() {
    // 既有 check("shutdown -h now") 未必拦；data 规则 R-shutdown 使其 block。
    let v = check_with_rules("shutdown -h now");
    assert!(v.is_block(), "data 规则应扩展为 block，得 {v:?}");
}

#[test]
fn data_rule_review_kept() {
    let v = check_with_rules("dd if=/dev/zero of=/dev/sda");
    assert!(matches!(v, CmdVerdict::Review(_) | CmdVerdict::Block(_)));
}

#[test]
fn safe_cmd_stays_allow_via_rules() {
    assert_eq!(check_with_rules("echo hello"), CmdVerdict::Allow);
}

#[test]
fn bad_rules_fail_closed() {
    // 坏数据解析失败（fail-closed 的根据）：解析层必须报错，调用方据此 Block。
    assert!(parse_rules("[[rule]]\nid=\"x\"\n").is_err());
    let r = parse_rules("[[rule]]\nid=\"x\"\nneedle=\"y\"\nverdict=\"block\"\n").unwrap();
    assert_eq!(r[0].verdict, RuleVerdict::Block);
}

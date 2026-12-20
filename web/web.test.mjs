// 前端纯壳测试（node --test）：WASM(wasm-bindgen) 判定/封签 + 页内无业务算法。
import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
const require = createRequire(import.meta.url);
const wasm = require("./pkg-node/factseal_web_wasm.js");

test("WASM 判定：阈值边界 / 负金额 / 三态", () => {
  assert.equal(wasm.gate_decide("refund", 5_000_000n, false), 1);
  assert.equal(wasm.gate_decide("refund", 1_000_000n, false), 0);
  assert.equal(wasm.gate_decide("refund", 1_000_001n, false), 1);
  assert.equal(wasm.gate_decide("export", 0n, true), 1);
  assert.equal(wasm.gate_decide("rm_rf", 0n, false), 2);
  assert.equal(wasm.gate_decide("refund", -100n, false), 2);
});

test("canonical_and_seal 与 CLI 一致（同一操作同封签）", () => {
  const s = wasm.canonical_and_seal("refund", 5_000_000n, false);
  assert.equal(s, "v1:d85917136e4a7fcf431b0a3f1aa24c781d22dedc3234366c9d5733daa447daad");
});

test("自定义策略上限同时约束判定与收据", () => {
  const cap = 500_000n;
  for (const [amount, expected] of [[cap, "allow"], [cap + 1n, "block"]]) {
    const code = wasm.gate_decide_cap("refund", amount, false, cap);
    const receipt = JSON.parse(wasm.gate_receipt_json_cap("refund", amount, false, cap));
    assert.equal(receipt.verdict, expected);
    assert.equal(code, expected === "allow" ? 0 : 1);
  }
});

test("前端纯壳：index.html 无业务算法、只 import WASM", () => {
  const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  assert.ok(html.includes("./pkg/factseal_web_wasm.js"), "应 import WASM pkg");
  assert.ok(!html.includes("crypto.subtle"), "不得前端自算 SHA");
  assert.ok(!html.includes("factseal-gate/v1|op="), "不得前端拼 canonical");
  assert.ok(!html.includes("prevSeal"), "不得前端维护审计链");
  assert.ok(html.includes("verdictIcon"), "三态图标应由页面渲染");
  assert.ok(html.includes("展开收据摘录"), "应提供可展开的收据摘录");
  assert.ok(html.includes("gate_decide_cap"), "策略判定必须调用 WASM 导出");
  assert.ok(html.includes("gate_receipt_json_cap"), "收据必须使用同一策略上限");
  assert.ok(html.includes("prefers-reduced-motion: reduce"), "减少动效偏好必须关闭动画过渡");
  assert.ok(html.includes("role=\"status\" aria-live=\"polite\""), "判定结果必须可被辅助技术播报");
  assert.ok(html.includes("role=\"tablist\""), "功能面板必须声明 tab 语义");
  assert.ok(html.includes("focus-visible"), "键盘焦点必须可见");
  assert.ok(html.includes("@media(max-width:620px)"), "窄屏布局必须有回退规则");
  assert.ok(html.includes("FactSeal stops high-risk AI actions before execution"), "引导区必须提供英文入口说明");
  assert.ok(html.includes("Auto demo"), "自动演示必须提供英文入口说明");
  assert.ok(!html.includes("fetch(\"https://"), "不得向外部地址发送数据");
  assert.ok(!html.includes("sendBeacon"), "不得使用埋点发送接口");
  assert.ok(!html.includes("analytics"), "不得引入分析埋点");
  assert.ok(html.includes("no credentials/PII/request body included"), "诊断信息必须声明脱敏边界");
});

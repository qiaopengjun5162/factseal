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
// ---- 发布看板风险状态纯逻辑（dashboard-risk-consistency 5.4）----
import {
  STATUS_META,
  classifyStatus,
  groupRisks,
  consistencyViolations,
  riskBlockTitle,
} from "./progress_risk.mjs";

test("风险状态 classifyStatus fail-closed：非法/缺失→unknown", () => {
  assert.equal(classifyStatus("open"), "open");
  assert.equal(classifyStatus("pending_external"), "pending_external");
  assert.equal(classifyStatus(undefined), "unknown");
  assert.equal(classifyStatus("widget"), "unknown");
  assert.equal(STATUS_META.unknown.cls, "unknown");
});

test("groupRisks：open 置顶、unknown 次之、closed 末尾", () => {
  const g = groupRisks([
    { risk_id: "c", status: "closed" },
    { risk_id: "o", status: "open" },
    { risk_id: "p", status: "pending_external" },
    { risk_id: "u", status: "widget" },
  ]);
  assert.deepEqual(g.map((x) => x.risk.risk_id), ["o", "u", "p", "c"]);
});

test("consistencyViolations：released+生产 open 报，仅个人试用不报", () => {
  const prodOpen = [{ risk_id: "RR-P0-CI-001", status: "open", impact_scope: ["生产服务"] }];
  assert.deepEqual(consistencyViolations(true, prodOpen), ["RR-P0-CI-001"]);
  const trialOpen = [
    { risk_id: "RR-P0-TRIAL-CLOSURE-001", status: "open", impact_scope: ["个人试用"] },
  ];
  assert.deepEqual(consistencyViolations(true, trialOpen), []);
  assert.deepEqual(consistencyViolations(false, prodOpen), []);
  const pend = [
    { risk_id: "RR-P0-DEPLOY-001", status: "pending_external", impact_scope: ["生产服务"] },
  ];
  assert.deepEqual(consistencyViolations(true, pend), []);
});

test("riskBlockTitle：四场景自洽", () => {
  assert.match(
    riskBlockTitle(true, [{ status: "open", impact_scope: ["个人试用"] }]),
    /仅影响个人试用.*不阻断/
  );
  assert.match(riskBlockTitle(true, []), /全部已满足/);
  assert.match(
    riskBlockTitle(false, [{ status: "open", impact_scope: ["生产服务"] }]),
    /未达成 released/
  );
  assert.match(riskBlockTitle(undefined, []), /未核实/);
  assert.match(
    riskBlockTitle(true, [{ status: "open", impact_scope: ["生产服务"] }]),
    /快照不一致/
  );
});

test("progress.html 风险区块静态断言", () => {
  const html = readFileSync(new URL("./progress.html", import.meta.url), "utf8");
  assert.ok(html.includes("progress_risk.mjs"), "应引入风险状态纯模块");
  assert.ok(html.includes("快照不一致"), "应含快照不一致告警文案");
  assert.ok(html.includes("须解除"), "开放项应标须解除");
  assert.ok(html.includes("仅影响个人试用"), "个人试用 open 应显式不阻断");
  assert.ok(!html.includes('fetch("https://'), "不得向外部发送数据");
});

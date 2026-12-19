// Web 前端逻辑测试（node --test，jest/playwright 风格）：
// 覆盖 WASM 判定（边界/负金额）、canonical 封签跨端一致、未知码 fail-closed。
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const wasmUrl = new URL("./factseal_web_wasm.wasm", import.meta.url);
let wasm;
test.before(async () => {
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmUrl), {});
  wasm = instance.exports;
});

// 前端 fail-closed 逻辑（与 index.html 的 TAG 一致）
const TAG = (c) => (c === 0 ? "ALLOW" : c === 2 ? "REVIEW" : "BLOCK");
// 与 core::gate::canonical_op 逐字一致（不含 channel）
const canonical = (op, cents, pii) => `factseal-gate/v1|op=${op}|amount_cents=${cents}|pii=${pii ? 1 : 0}`;

test("wasm 判定：阈值边界 / 负金额 / 三态", () => {
  assert.equal(wasm.gate_decide_code(0, 5_000_000n, 0), 1, "5万退款 block");
  assert.equal(wasm.gate_decide_code(0, 1_000_000n, 0), 0, "=上限 allow");
  assert.equal(wasm.gate_decide_code(0, 1_000_001n, 0), 1, "上限+1 block");
  assert.equal(wasm.gate_decide_code(1, 0n, 1), 1, "含PII导出 block");
  assert.equal(wasm.gate_decide_code(4, 0n, 0), 2, "未知操作 review");
  assert.equal(wasm.gate_decide_code(0, -100n, 0), 2, "负金额 review（fail-closed）");
});

test("canonical 封签与 CLI 一致（同一操作同封签）", () => {
  const h = createHash("sha256").update(canonical("refund", 5_000_000, false)).digest("hex");
  assert.equal(h, "d85917136e4a7fcf431b0a3f1aa24c781d22dedc3234366c9d5733daa447daad");
});

test("未知判定码 fail-closed 为 BLOCK", () => {
  assert.equal(TAG(0), "ALLOW");
  assert.equal(TAG(1), "BLOCK");
  assert.equal(TAG(2), "REVIEW");
  assert.equal(TAG(9), "BLOCK", "未知码必须 fail-closed");
});

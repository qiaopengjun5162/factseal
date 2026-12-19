// 前端纯壳静态断言：index.html 不得包含业务算法（canonical 拼接 / WebCrypto / JS 审计链）。
import { readFileSync } from "node:fs";
const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
const bad = [
  ["crypto.subtle", "前端自行做 SHA-256"],
  ["factseal-gate/v1|op=", "前端自行拼 canonical"],
  ["prevSeal", "前端自行维护审计链"],
];
let fail = 0;
for (const [needle, why] of bad) { if (html.includes(needle)) { console.error("[FAIL]", why, "-> 命中", needle); fail++; } }
if (!html.includes("./pkg/factseal_web_wasm.js")) { console.error("[FAIL] 未 import WASM pkg"); fail++; }
if (fail === 0) console.log("[ok] 前端纯壳：无业务算法，仅 import WASM pkg 调用");
process.exit(fail ? 1 : 0);

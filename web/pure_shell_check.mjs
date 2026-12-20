// 前端静态断言（16.2）：纯壳（无业务算法）+ CSP + SRI。
// 1) web/index.html 与 www/index.html 不得含业务算法（canonical 拼接 / WebCrypto / JS 审计链）；
// 2) 两页均须含 Content-Security-Policy；
// 3) www 的外部资源（app.js / styles.css）须带 SRI integrity。
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const read = (p) => readFileSync(new URL(p, import.meta.url), "utf8");
let fail = 0;
const err = (m) => {
  console.error("[FAIL]", m);
  fail++;
};

const BAD = [
  ["crypto.subtle", "前端自行做 SHA-256"],
  ["factseal-gate/v1|op=", "前端自行拼 canonical"],
  ["prevSeal", "前端自行维护审计链"],
];

function checkPureShell(name, html) {
  for (const [needle, why] of BAD) {
    if (html.includes(needle)) err(`${name}: ${why} -> 命中 ${needle}`);
  }
}

const web = read("./index.html");
checkPureShell("web/index.html", web);
if (!web.includes("Content-Security-Policy")) err("web/index.html 缺 CSP");
if (!web.includes("./pkg/factseal_web_wasm.js")) err("web/index.html 未 import WASM pkg");
if (!web.includes("connect-src 'self' http://127.0.0.1:* http://localhost:*")) err("web/index.html CSP 仅允许本地连接");
if (web.includes("connect-src https:") || web.includes("sendBeacon") || web.includes("analytics")) {
  err("web/index.html 含外部连接或遥测入口");
}
for (const needle of ["gate_decide_cap", "gate_receipt_json_cap", "no credentials/PII/request body included"]) {
  if (!web.includes(needle)) err(`web/index.html 缺少纯壳边界断言目标：${needle}`);
}

// timeline.html：只读时间线可视化（P1，源自 Scope），纯渲染、无业务算法。
const tl = read("./timeline.html");
checkPureShell("web/timeline.html", tl);
if (!tl.includes("Content-Security-Policy")) err("web/timeline.html 缺 CSP");

const wwwPath = "../www/index.html";
const www = read(wwwPath);
checkPureShell("www/index.html", www);
if (!www.includes("Content-Security-Policy")) err("www/index.html 缺 CSP");
if (!www.includes("LEGACY") || !www.includes("不是主入口")) err("www/index.html 缺 legacy 非入口声明");
const sriCount = (www.match(/integrity="sha384-/g) || []).length;
if (sriCount < 2) err(`www/index.html 外部资源 SRI 不足（需 app.js + styles.css，实际 ${sriCount}）`);

// www/install.html：纯渲染安装向导，需 CSP 且无业务算法。
const inst = read("../www/install.html");
checkPureShell("www/install.html", inst);
if (!inst.includes("Content-Security-Policy")) err("www/install.html 缺 CSP");

// P4-完整性.1：构建/CI 层 wasm sha256 与 integrity.json fail-closed 比对
// （运行时 crypto.subtle 会破纯壳，故锚定构建层）。
try {
  const integ = JSON.parse(read("./integrity.json"));
  const root = new URL("../", import.meta.url);
  const bytes = readFileSync(new URL(integ.path, root));
  const h = createHash("sha256").update(bytes).digest("hex");
  if (h !== integ.sha256) err(`integrity 不一致：wasm ${h} != integrity.json ${integ.sha256}`);
} catch (e) {
  err("integrity 检查失败：" + e);
}

if (fail === 0) {
  console.log("[ok] 前端纯壳 + CSP + SRI：无业务算法、无外部遥测、www 外部资源带 SRI");
}
process.exit(fail ? 1 : 0);

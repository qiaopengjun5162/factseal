// 三端一致性 + 跨端封签一致：CLI / MCP / Web(WASM, wasm-bindgen) 判定与封签必须完全一致。
const { spawnSync } = require("child_process");
const path = require("path");
const ROOT = "/Users/qiaopengjun/Code/Rust/factseal";
const CLI = path.join(ROOT, "target/debug/factseal");
const wasm = require(path.join(ROOT, "web/pkg-node/factseal_web_wasm.js"));

const cases = [
  { op: "refund", yuan: 5000, pii: false, exp: "ALLOW" },
  { op: "refund", yuan: 50000, pii: false, exp: "BLOCK" },
  { op: "refund", yuan: 10000, pii: false, exp: "ALLOW" },
  { op: "export", yuan: 0, pii: true, exp: "BLOCK" },
  { op: "export", yuan: 0, pii: false, exp: "ALLOW" },
  { op: "db_delete", yuan: 0, pii: false, exp: "ALLOW" },
  { op: "rm_rf", yuan: 0, pii: false, exp: "REVIEW" },
];

function cli(c) {
  const a = [CLI, "decide", c.op, String(c.yuan)];
  if (c.pii) a.push("--pii");
  const out = spawnSync(a[0], a.slice(1), { encoding: "utf8" }).stdout || "";
  const tag = (out.match(/决策\s+(ALLOW|BLOCK|REVIEW)/) || [])[1] || "?";
  const seal = (out.match(/[0-9a-f]{64}/) || [])[0] || "?";
  return { tag, seal };
}
function mcp(c) {
  const req = JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "gate_decide", arguments: { op_type: c.op, amount_cents: c.yuan * 100, contains_pii: c.pii } } });
  const out = spawnSync(CLI, ["mcp"], { input: req + "\n", encoding: "utf8" }).stdout || "";
  const tag = (out.match(/"text":"(ALLOW|BLOCK|REVIEW)/) || [])[1] || "?";
  const seal = (out.match(/seal=v1:([0-9a-f]{64})/) || [])[1] || "?";
  return { tag, seal };
}
function webTag(c) {
  const code = wasm.gate_decide(c.op, BigInt(c.yuan * 100), c.pii);
  return code === 0 ? "ALLOW" : code === 2 ? "REVIEW" : "BLOCK";
}
function webSeal(c) {
  return wasm.canonical_and_seal(c.op, BigInt(c.yuan * 100), c.pii).replace(/^v1:/, "");
}

let ok = true;
console.log("case".padEnd(22), "CLI".padEnd(7), "MCP".padEnd(7), "WEB".padEnd(7), "封签三方一致", "判定");
for (const c of cases) {
  const a = cli(c), b = mcp(c), wt = webTag(c), ws = webSeal(c);
  const sealAgree = a.seal === b.seal && b.seal === ws && a.seal !== "?";
  const tagAgree = a.tag === b.tag && b.tag === wt && a.tag === c.exp;
  if (!sealAgree || !tagAgree) ok = false;
  console.log(`${c.op} ${c.yuan}${c.pii ? "+pii" : ""}`.padEnd(22), a.tag.padEnd(7), b.tag.padEnd(7), wt.padEnd(7),
    (sealAgree ? "一致" : "分歧").padEnd(12), tagAgree ? "OK" : "MISMATCH");
}
console.log(ok ? "\n三端判定一致 + 跨端封签一致（v1，canonical唯一权威）：全部通过" : "\n有不一致！");
process.exit(ok ? 0 : 1);

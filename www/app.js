
const resp = await fetch('./factseal_web_wasm.wasm');
const buf = await resp.arrayBuffer();
const { instance } = await WebAssembly.instantiate(buf, {});
const gateDecide = instance.exports.gate_decide_code;
const OP = ['refund','export','db_delete','device_cmd','other'];
const CAP = 1000000;

const esc = s => String(s).replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
function reason(code, kind, amt, pii){
  if(code===1){ return kind===0 ? `退款 ${amt} 分超过单笔上限 ${CAP} 分` : '导出目标含 PII（身份证/手机号等），禁止'; }
  if(code===2){ return `操作类型「${OP[kind]}」不在授权白名单，转人工复核`; }
  return '满足全部策略，放行';
}
async function sha256hex(s){
  const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(s));
  return [...new Uint8Array(d)].map(b=>b.toString(16).padStart(2,'0')).join('');
}
const card = document.getElementById('card');
const detail = document.getElementById('detail');
const auditList = document.getElementById('auditList');
let seq = 0;

async function decide(kind, amt, pii){
  amt = Number(amt);
  if (!Number.isInteger(amt) || amt < 0 || amt > Number.MAX_SAFE_INTEGER) {
    card.className = 'card block'; card.textContent = 'BLOCK';
    detail.textContent = '金额非法（仅非负整数且 ≤2^53-1）——fail-closed';
    return;
  }
  let code;
  try { code = gateDecide(kind, BigInt(amt), pii?1:0); }
  catch (e) {
    card.className = 'card block'; card.textContent = 'BLOCK';
    detail.textContent = '判定异常 fail-closed'; return;
  }
  const tag = ['allow','block','review'][code];
  const name = ['ALLOW','BLOCK','REVIEW'][code];
  const canonical = `factseal-gate/v1|op=${OP[kind]}|amount_cents=${amt}|pii=${pii?1:0}`;
  const seal = await sha256hex(canonical);           // 浏览器当场重算封签（与 CLI 同格式）
  card.className = 'card '+tag;
  card.textContent = name;
  detail.textContent = '命中原因：' + reason(code,kind,amt,pii) + '\n' +
    '规范字节：' + canonical + '\n' +
    'SHA-256 封签：' + seal + '\n' +
    '（判定来自 WASM 同构内核；封签可用 CLI 复核）';
  seq += 1;
  const li = document.createElement('li');
  li.innerHTML = `<span class="tag ${esc(tag)}">${esc(name)}</span> #${seq} ${esc(OP[kind])} ${esc(amt)}分 pii=${pii?1:0} seal=${esc(seal.slice(0,12))}…`;
  auditList.prepend(li);
}

const presets = [
  {t:'退款 5000 元（放行）', k:0, a:500000, p:false},
  {t:'退款 50000 元（拦截）', k:0, a:5000000, p:false},
  {t:'导出含身份证（拦截）', k:1, a:0, p:true},
  {t:'rm -rf / 未知操作（复核）', k:4, a:0, p:false},
];
const box = document.getElementById('presets');
presets.forEach(pr=>{
  const b=document.createElement('button');
  b.textContent=pr.t;
  b.onclick=()=>{document.getElementById('opType').value=String(pr.k);document.getElementById('amount').value=String(pr.a);document.getElementById('pii').checked=pr.p;decide(pr.k,pr.a,pr.p);};
  box.appendChild(b);
});
document.getElementById('run').onclick=()=>{
  const kind=parseInt(document.getElementById('opType').value,10);
  const amt=parseInt(document.getElementById('amount').value||'0',10);
  const pii=document.getElementById('pii').checked;
  decide(kind,amt,pii);
};
decide(0,500000,false);

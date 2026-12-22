// 发布看板风险状态纯逻辑（无 DOM、无副作用）。与评估器 release_assess.rs 的 RiskStatus 共用同一字符串约定（单一事实源）。
export const STATUS_META = {
  open: { label: "仍开放", cls: "open" },
  closed: { label: "已关闭", cls: "closed" },
  pending_external: { label: "外部待取得", cls: "pending" },
  unknown: { label: "状态未知（保守开放）", cls: "unknown" },
};

const KNOWN = new Set(["open", "closed", "pending_external"]);
const ORDER = { open: 0, unknown: 1, pending_external: 2, closed: 3 };

export function classifyStatus(raw) {
  return KNOWN.has(raw) ? raw : "unknown";
}

function isProductionScope(risk) {
  const scopes = Array.isArray(risk && risk.impact_scope) ? risk.impact_scope : [];
  return scopes.some((s) => s === "生产服务" || s === "外部合规结论");
}

// open 置顶，其后 unknown（保守），再 pending_external，最后 closed；单次 O(N)。
export function groupRisks(risks) {
  return (risks || [])
    .map((risk) => ({ risk, status: classifyStatus(risk && risk.status) }))
    .sort((a, b) => ORDER[a.status] - ORDER[b.status]);
}

// 一致性不变量：released 且存在"生产服务/外部合规结论"范围且 status=open 的风险 → 返回其 risk_id。
export function consistencyViolations(released, risks) {
  if (released !== true) return [];
  return (risks || [])
    .filter((risk) => classifyStatus(risk && risk.status) === "open" && isProductionScope(risk))
    .map((risk) => risk.risk_id);
}

// 动态自洽标题。
export function riskBlockTitle(released, risks) {
  const statuses = (risks || []).map((risk) => classifyStatus(risk && risk.status));
  const openCount = statuses.filter((s) => s === "open").length;
  const prodOpen = (risks || []).filter(
    (risk) => classifyStatus(risk && risk.status) === "open" && isProductionScope(risk)
  ).length;
  if (released === true) {
    if (prodOpen > 0) return "风险与关闭条件：released 但存在生产/外部范围开放项（快照不一致，见告警）";
    if (openCount === 0) return "风险与关闭条件：全部已满足，不阻断发布";
    return "风险与关闭条件：已达成 released；开放项仅影响个人试用，不阻断生产发布";
  }
  if (released === false) {
    return "风险与关闭条件：未达成 released，下列 " + openCount + " 项须解除";
  }
  return "风险与关闭条件：发布结论未核实";
}

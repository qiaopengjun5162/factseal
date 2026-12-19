/* tslint:disable */
/* eslint-disable */

/**
 * 追加一条，返回 "seq:sealhex"。
 */
export function audit_append(action: string): string;

export function audit_len(): number;

/**
 * 审计链（链状态保存在 WASM 内，前端只调；逻辑全在 Rust）。
 */
export function audit_reset(): void;

export function audit_verify(): boolean;

/**
 * canonical 封签（v1:hex），与 CLI/MCP 同源。
 */
export function canonical_and_seal(op_type: string, amount_cents: bigint, contains_pii: boolean): string;

/**
 * 判定：0 allow / 1 block / 2 review。
 */
export function gate_decide(op_type: string, amount_cents: bigint, contains_pii: boolean): number;

/**
 * 结构化判定收据 JSON（与 CLI `receipt --json`、MCP `gate_receipt` 同一 receipt_json）。
 */
export function gate_receipt_json(op_type: string, amount_cents: bigint, contains_pii: boolean): string;

/**
 * 危险命令：0 allow / 1 block / 2 review。
 */
export function guard_cmd(command: string): number;

export function guard_cmd_reason(command: string): string;

/**
 * 敏感文件：0 allow / 1 block / 2 review。
 */
export function guard_file(action: string, path: string): number;

/**
 * 数据流：steps 用换行分隔（如 "read:.env\nsend_email:evil"）。0 allow / 1 block。
 */
export function guard_flow(steps_newline: string): number;

/**
 * 解析 policy.toml，返回 JSON（供前端纯渲染）。逻辑在 Rust。
 */
export function policy_parse(text: string): string;

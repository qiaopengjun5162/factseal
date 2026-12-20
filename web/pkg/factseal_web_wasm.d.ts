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
 * 判定（自定义上限 cap_cents，分）：0 allow / 1 block / 2 review。
 * 分配一段可写缓冲（1A.1 安全版）：返回 `Vec<u8>`（wasm-bindgen 暴露为 Uint8Array），
 * 以安全抽象替代裸 `(ptr,len)`，避免 `unsafe`（守 workspace `forbid(unsafe_code)` 红线）。
 */
export function factseal_alloc(len: number): Uint8Array;

/**
 * 释放（消费）缓冲：JS 交回后由 Rust 回收。安全版无裸指针。
 */
export function factseal_free(buf: Uint8Array | number[]): void;

/**
 * 判定：0 allow / 1 block / 2 review。
 */
export function gate_decide(op_type: string, amount_cents: bigint, contains_pii: boolean): number;

export function gate_decide_cap(op_type: string, amount_cents: bigint, contains_pii: boolean, cap_cents: bigint): number;

/**
 * 结构化判定收据 JSON（与 CLI `receipt --json`、MCP `gate_receipt` 同一 receipt_json）。
 */
export function gate_receipt_json(op_type: string, amount_cents: bigint, contains_pii: boolean): string;

/**
 * 结构化判定收据 JSON（使用调用方提供的退款上限，和 `gate_decide_cap` 同源）。
 */
export function gate_receipt_json_cap(op_type: string, amount_cents: bigint, contains_pii: boolean, cap_cents: bigint): string;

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

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly audit_append: (a: number, b: number) => [number, number];
    readonly audit_len: () => number;
    readonly audit_reset: () => void;
    readonly audit_verify: () => number;
    readonly canonical_and_seal: (a: number, b: number, c: bigint, d: number) => [number, number];
    readonly factseal_alloc: (a: number) => [number, number];
    readonly factseal_free: (a: number, b: number) => void;
    readonly gate_decide: (a: number, b: number, c: bigint, d: number) => number;
    readonly gate_decide_cap: (a: number, b: number, c: bigint, d: number, e: bigint) => number;
    readonly gate_receipt_json: (a: number, b: number, c: bigint, d: number) => [number, number];
    readonly gate_receipt_json_cap: (a: number, b: number, c: bigint, d: number, e: bigint) => [number, number];
    readonly guard_cmd: (a: number, b: number) => number;
    readonly guard_cmd_reason: (a: number, b: number) => [number, number];
    readonly guard_file: (a: number, b: number, c: number, d: number) => number;
    readonly guard_flow: (a: number, b: number) => number;
    readonly policy_parse: (a: number, b: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;

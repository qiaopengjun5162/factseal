/* tslint:disable */
/* eslint-disable */
export const memory: WebAssembly.Memory;
export const audit_append: (a: number, b: number) => [number, number];
export const audit_len: () => number;
export const audit_reset: () => void;
export const audit_verify: () => number;
export const canonical_and_seal: (a: number, b: number, c: bigint, d: number) => [number, number];
export const factseal_alloc: (a: number) => [number, number];
export const factseal_free: (a: number, b: number) => void;
export const gate_decide: (a: number, b: number, c: bigint, d: number) => number;
export const gate_decide_cap: (a: number, b: number, c: bigint, d: number, e: bigint) => number;
export const gate_receipt_json: (a: number, b: number, c: bigint, d: number) => [number, number];
export const gate_receipt_json_cap: (a: number, b: number, c: bigint, d: number, e: bigint) => [number, number];
export const guard_cmd: (a: number, b: number) => number;
export const guard_cmd_reason: (a: number, b: number) => [number, number];
export const guard_file: (a: number, b: number, c: number, d: number) => number;
export const guard_flow: (a: number, b: number) => number;
export const policy_parse: (a: number, b: number) => [number, number];
export const __wbindgen_externrefs: WebAssembly.Table;
export const __wbindgen_malloc: (a: number, b: number) => number;
export const __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
export const __wbindgen_free: (a: number, b: number, c: number) => void;
export const __wbindgen_start: () => void;

/* @ts-self-types="./factseal_web_wasm.d.ts" */

/**
 * 追加一条，返回 "seq:sealhex"。
 * @param {string} action
 * @returns {string}
 */
export function audit_append(action) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(action, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.audit_append(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @returns {number}
 */
export function audit_len() {
    const ret = wasm.audit_len();
    return ret >>> 0;
}

/**
 * 审计链（链状态保存在 WASM 内，前端只调；逻辑全在 Rust）。
 */
export function audit_reset() {
    wasm.audit_reset();
}

/**
 * @returns {boolean}
 */
export function audit_verify() {
    const ret = wasm.audit_verify();
    return ret !== 0;
}

/**
 * canonical 封签（v1:hex），与 CLI/MCP 同源。
 * @param {string} op_type
 * @param {bigint} amount_cents
 * @param {boolean} contains_pii
 * @returns {string}
 */
export function canonical_and_seal(op_type, amount_cents, contains_pii) {
    let deferred4_0;
    let deferred4_1;
    try {
        const val2 = BigInt.asIntN(64, amount_cents);
        const val3 = +contains_pii;
        const ptr0 = passStringToWasm0(op_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.canonical_and_seal(ptr0, len0, val2, val3);
        deferred4_0 = ret[0];
        deferred4_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
    }
}

/**
 * 判定（自定义上限 cap_cents，分）：0 allow / 1 block / 2 review。
 * 分配一段可写缓冲（1A.1 安全版）：返回 `Vec<u8>`（wasm-bindgen 暴露为 Uint8Array），
 * 以安全抽象替代裸 `(ptr,len)`，避免 `unsafe`（守 workspace `forbid(unsafe_code)` 红线）。
 * @param {number} len
 * @returns {Uint8Array}
 */
export function factseal_alloc(len) {
    const ret = wasm.factseal_alloc(len);
    var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    return v1;
}

/**
 * 释放（消费）缓冲：JS 交回后由 Rust 回收。安全版无裸指针。
 * @param {Uint8Array | number[]} buf
 */
export function factseal_free(buf) {
    const ptr0 = passArray8ToWasm0(buf, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    wasm.factseal_free(ptr0, len0);
}

/**
 * 判定：0 allow / 1 block / 2 review。
 * @param {string} op_type
 * @param {bigint} amount_cents
 * @param {boolean} contains_pii
 * @returns {number}
 */
export function gate_decide(op_type, amount_cents, contains_pii) {
    const val2 = BigInt.asIntN(64, amount_cents);
    const val3 = +contains_pii;
    const ptr0 = passStringToWasm0(op_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.gate_decide(ptr0, len0, val2, val3);
    return ret;
}

/**
 * @param {string} op_type
 * @param {bigint} amount_cents
 * @param {boolean} contains_pii
 * @param {bigint} cap_cents
 * @returns {number}
 */
export function gate_decide_cap(op_type, amount_cents, contains_pii, cap_cents) {
    const val2 = BigInt.asIntN(64, amount_cents);
    const val3 = +contains_pii;
    const val4 = BigInt.asIntN(64, cap_cents);
    const ptr0 = passStringToWasm0(op_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.gate_decide_cap(ptr0, len0, val2, val3, val4);
    return ret;
}

/**
 * 结构化判定收据 JSON（与 CLI `receipt --json`、MCP `gate_receipt` 同一 receipt_json）。
 * @param {string} op_type
 * @param {bigint} amount_cents
 * @param {boolean} contains_pii
 * @returns {string}
 */
export function gate_receipt_json(op_type, amount_cents, contains_pii) {
    let deferred4_0;
    let deferred4_1;
    try {
        const val2 = BigInt.asIntN(64, amount_cents);
        const val3 = +contains_pii;
        const ptr0 = passStringToWasm0(op_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.gate_receipt_json(ptr0, len0, val2, val3);
        deferred4_0 = ret[0];
        deferred4_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
    }
}

/**
 * 结构化判定收据 JSON（使用调用方提供的退款上限，和 `gate_decide_cap` 同源）。
 * @param {string} op_type
 * @param {bigint} amount_cents
 * @param {boolean} contains_pii
 * @param {bigint} cap_cents
 * @returns {string}
 */
export function gate_receipt_json_cap(op_type, amount_cents, contains_pii, cap_cents) {
    let deferred5_0;
    let deferred5_1;
    try {
        const val2 = BigInt.asIntN(64, amount_cents);
        const val3 = +contains_pii;
        const val4 = BigInt.asIntN(64, cap_cents);
        const ptr0 = passStringToWasm0(op_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.gate_receipt_json_cap(ptr0, len0, val2, val3, val4);
        deferred5_0 = ret[0];
        deferred5_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred5_0, deferred5_1, 1);
    }
}

/**
 * 危险命令：0 allow / 1 block / 2 review。
 * @param {string} command
 * @returns {number}
 */
export function guard_cmd(command) {
    const ptr0 = passStringToWasm0(command, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.guard_cmd(ptr0, len0);
    return ret;
}

/**
 * @param {string} command
 * @returns {string}
 */
export function guard_cmd_reason(command) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(command, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.guard_cmd_reason(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * 敏感文件：0 allow / 1 block / 2 review。
 * @param {string} action
 * @param {string} path
 * @returns {number}
 */
export function guard_file(action, path) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(action, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    const ret = wasm.guard_file(ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * 数据流：steps 用换行分隔（如 "read:.env\nsend_email:evil"）。0 allow / 1 block。
 * @param {string} steps_newline
 * @returns {number}
 */
export function guard_flow(steps_newline) {
    const ptr0 = passStringToWasm0(steps_newline, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.guard_flow(ptr0, len0);
    return ret;
}

/**
 * 解析 policy.toml，返回 JSON（供前端纯渲染）。逻辑在 Rust。
 * @param {string} text
 * @returns {string}
 */
export function policy_parse(text) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.policy_parse(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./factseal_web_wasm_bg.js": import0,
    };
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('factseal_web_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };

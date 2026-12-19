# 踩坑清单（先读，能省 90% 时间）

## 文件写入
- **本类编辑器/环境可能出现「文件被重复/交错写入」故障**（write/edit 在并发或重试时把内容写两遍、甚至把不同函数体拼错）。
  - 对策：用 **Python 直接 `open(path,'w')` 落盘**（最稳）；写完用 `read`/行数校验；`edit` 后检查是否出现重复（如 `pub mod gate;` 出现两次、函数体重复）。
  - 报错信号：`E0428 name defined multiple times`、`E0753 inner doc comment`。

## Kani
- `Operation not permitted (os error 1) .../target/kaniXXXX`：**沙箱不许写 workspace target 的临时目录**。
  - 对策：`CARGO_TARGET_DIR=/tmp/kani-target cargo kani`。
- `no matching package named kani found`：你在 Cargo.toml 加了 `kani` 依赖。**删掉**——`cargo kani` 自动注入 `--extern kani`。

## crates / 网络
- `index.crates.io` / `static.crates.io` 可能 DNS 不通（拉不到依赖）。
  - 对策：配 rsproxy 镜像 `~/.cargo/config.toml`：
    ```toml
    [source.crates-io]
    replace-with = "rsproxy-sparse"
    [source.rsproxy-sparse]
    registry = "sparse+https://rsproxy.cn/index/"
    ```
    或用代理（`HTTPS_PROXY=http://127.0.0.1:<port>`）。`cargo kani setup` 下 CBMC 需要 GitHub，走代理。
- **核心保持零外部依赖**：断网可 `cargo build` / `lake build` 复核，也便于编 WASM。

## Lean
- 版本漂移会让已验证证明编译不过：**锁 `lean-toolchain`**，与既有资产同版本、复用 `.lake` 缓存。
- 规格里的阈值常量与实现各写一份是**刻意**的——由对账守一致，不要 import 实现常量（否则"自己等于自己"啥也没验）。

## MCP（stdio）
- MCP stdio 传输是 **newline-delimited JSON-RPC 2.0**（一行一条），**不是** LSP 的 Content-Length 头。
- `initialize` 回 capabilities；`tools/list` 回工具表；`tools/call` 回 `{content:[{type:"text",...}], isError}`。
- `notifications/initialized` 等通知**无 id，不要回**。拦截用 `isError:true` 表达。

## WASM
- JS 调 i64 参数/返回**必须用 BigInt**（`f(0, 5000000n, 0)`）。
- 加载用 `WebAssembly.instantiate(arrayBuffer)`（避免 .wasm 的 MIME 问题，`instantiateStreaming` 对 MIME 敏感）。
- 浏览器用 `crypto.subtle.digest('SHA-256', ...)`，与 Rust 端 SHA-256 同算法；输入字节格式必须与 Rust `canonical` 逐字一致。

## 设计红线
- **canonical 唯一权威**：三端封签输入只有一份定义；封签**不含 channel/来源**，否则同一操作跨端封签不一致、"可复核"破产。
- **金额用 i64 最小单位**（分），不用浮点；op_type 用枚举。
- **fail-closed**：review 兜底，绝不默认放行；闸门不可用时下游拒绝执行。
- **诚实边界**：只证"规则定好后实现忠实、执行无漏、代码健壮"，**不证**规则本身合法/符合现实。

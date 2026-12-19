# 真实客户端接入（Claude Code / Cursor / 码道）

1. 先构建 release 二进制：
   ```bash
   cargo build --release -p factseal-cli     # 产物: target/release/factseal
   ```
2. 把对应 json 里的 `/ABS/PATH/factseal` 换成你的绝对路径：
   - **Claude Code**：`claude-code.mcp.json` → 合并进项目 `.mcp.json` 或 `~/.claude.json` 的 `mcpServers`
   - **Cursor**：`cursor.mcp.json` → 项目 `.cursor/mcp.json`
   - **码道 / CodeArts**：`codearts.mcp.json` → MCP 设置里加 stdio server
3. 验证：
   ```bash
   echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gate_decide","arguments":{"op_type":"refund","amount_cents":5000000,"contains_pii":false}}}' | ./target/release/factseal mcp
   # 期望 isError:true（BLOCK）+ 收据
   ```
4. Agent 侧工具名：`gate_decide` / `guard_cmd` / `guard_flow` / `guard_file` / `gate_receipt`。
   > 想用**服务端权威模式**？让 Agent 调 HTTP `/decide`（见 `docs/SERVICE.md`/`docs/openapi.yaml`），并把 `factseal-server` 跑起来。

> 诚实：MCP 走本地 stdio（`factseal mcp`），与 CLI 同源；服务端模式是另一个入口。真实客户端联调需你在对应工具里实测。

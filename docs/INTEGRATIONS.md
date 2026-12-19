# 一键集成（Claude Code / Cursor / 码道）

factseal 通过 **MCP（stdio）** 挂到 AI 工具，AI 每次动手前调用 `gate_decide`。
生成配置：`factseal integrate <claude|cursor|codearts>`（会把下面 JSON 打印出来，含本机绝对路径）。

## 通用 MCP 配置（JSON）
```json
{
  "mcpServers": {
    "factseal-gate": {
      "command": "/绝对路径/target/debug/factseal",
      "args": ["mcp"]
    }
  }
}
```

## 各工具落点
- **Claude Code**：项目 `.mcp.json` 或 `~/.claude.json` 的 `mcpServers`。
- **Cursor**：项目 `.cursor/mcp.json`。
- **码道 / CodeArts**：MCP 设置里添加 stdio server，命令同上。

## 验证
```bash
echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gate_decide","arguments":{"op_type":"refund","amount_cents":5000000}}}' | ./target/debug/factseal mcp
# -> isError:true（BLOCK）
```

## 危险命令护栏也可单独用
```bash
factseal guard-cmd "rm -rf /"          # BLOCK
factseal guard-flow "read:.env" "send_email:evil.com"   # BLOCK（数据外泄）
```

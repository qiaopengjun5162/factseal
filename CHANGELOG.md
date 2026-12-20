# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)；版本号尽量语义化。

## [Unreleased]
### Added
- 生产交付文档补齐：LICENSE、CHANGELOG、QUICKSTART、TROUBLESHOOTING、PERFORMANCE、API、OPERATIONS、MILESTONES。

## [0.1.0] - 2026-12-20
### Added
- P0–P5 完整能力：判定 `decide`/`receipt[--json]`/`guard-cmd|flow|file`/`decide-policy`/`seal`/`verify`/`demo`；MCP 5 工具与 `integrate`；Web 三屏（策略/拦截/审计，Rust→WASM 纯壳）；服务端（axum + SQLite/PG + ReBAC 鉴权 + Ed25519 证据签名）；工作流 `WorkflowGuard`。
- 三端一致（CLI/MCP/Web-WASM）同判定同封签；审计链 + 封签 + 可复核收据。
- 三层验证网：单元/黄金/差分测试；Kani 有界证明；Lean 独立规格 + 50 组穷举对账；`proof-honesty` 反注水门禁。
- 部署与运维：Dockerfile、docker-compose（server/sqlite/可选 PG/nginx）、init/start/stop/upgrade/rollback 脚本、健康检查 `/healthz` `/readyz` `/metrics`。
- 等保 2.0 预评估报告 + 通信加密(TLS)/限流/身份头剥离整改 + 管理制度模板。

### Security
- 多轮安全加固：前端 XSS 转义 + SRI、`forbid(unsafe_code)` 全覆盖、常量时间比较、MCP `\uXXXX` 解析与 README isError fail-closed、`policytighten` 方向修正、`decide-policy` 非法金额拒绝、签名种子改环境变量、脚本 fail-open 修复、gates 指纹锁全字段、PRAGMA 白名单、sqlite `u32::try_from`、依赖 `ed25519-dalek 2→3`（修 curve25519 CVE）。
- 依赖：登记 libsqlite3 CVE 治理路径（`docs/SECURITY_DEPENDENCIES.md`）。

### Fixed
- 修复 `bench_http.sh`/`acceptance.sh` 鉴权模式与端点（`/healthz`）不一致，避免"假绿/假基准"。
- `docs/openapi.yaml` 端点与实现对齐（`/healthz`）。

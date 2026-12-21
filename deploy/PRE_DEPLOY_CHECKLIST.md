# FactSeal 部署前检查清单（任务 4）

## 一、本地环境
- [ ] Rust 工具链可用（`cargo --version`），能 `cargo build --release` 产出 `dist/factseal`
- [ ] Docker + Docker Compose 可用（容器编排实测）
- [ ] 本机/目标 PostgreSQL 可连（`pg_isready`），测试库就绪
- [ ] 已通过实测：`fault_drill.sh`、`pg_it.sh`、`acceptance.sh`、`monitor.sh`、`upgrade.sh`+`rollback.sh`、nginx TLS

## 二、云账号
- [ ] 华为云账号可用，`access_key`/`secret_key` 已配置
- [ ] `region = cn-north-4` 已确认
- [ ] ECS 实例（2 核 4GB / Ubuntu 22.04）已创建并绑定 EIP

## 三、网络准备
- [ ] EIP 已分配并绑定 ECS
- [ ] 安全组入方向已放行 80/443，其余端口默认拒绝
- [ ] 域名/证书（可选）已就绪；自签证书仅用于测试，私钥不入库

## 四、应用文件
- [ ] 部署目录 `/var/www/factseal` 已创建
- [ ] release 二进制与 `deploy/manifest.local.json`、`proofs/provenance.json` 绑定当前候选提交且产物摘要一致
- [ ] `secrets.tfvars` 已按 `secrets.tfvars.example` 填写且未入库
- [ ] 凭据文件（`credentials.json`/`capabilities.json`）仅含 SHA-256 摘要与真实授权，未提交明文 secret
- [ ] 环境变量 `DATABASE_URL` / `FACTSEAL_STORAGE` / `FACTSEAL_AUTH_MODE` / `FACTSEAL_CREDENTIALS` / `FACTSEAL_CAPABILITIES` 已配置
- [ ] `deploy/runtime-evidence.json`、`deploy/deployer-signoff.json`、`third-party/assessment.json`（个人自评估）已按真实情况填写并绑定候选提交

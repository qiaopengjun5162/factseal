-- 0003_config.sql —— 配置中心（6.1）：版本化 + 审计 + 回滚。
-- 键值配置按 (tenant, key, version) 版本化；updated_by/created_at 留痕；回滚 = 追加新版本。
CREATE TABLE IF NOT EXISTS config (
    tenant     TEXT   NOT NULL,
    key        TEXT   NOT NULL,
    version    BIGINT NOT NULL,
    value      TEXT   NOT NULL,
    updated_by TEXT   NOT NULL,
    created_at TEXT   NOT NULL,
    PRIMARY KEY (tenant, key, version)
);
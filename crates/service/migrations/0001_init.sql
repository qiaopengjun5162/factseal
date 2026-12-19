-- 0001_init.sql —— 审计链 + 策略（PostgreSQL 后端；与 SQLite schema 语义对齐）
-- 多租户：audit 以 (tenant, seq) 复合主键、每租户独立链；policy 以 (tenant, version) 复合主键。
-- created_at 统一用 TEXT（与 SQLite 对齐），写库时 now()::text 落盘，便于双后端逐字节对账。
CREATE TABLE IF NOT EXISTS audit (
    tenant     TEXT   NOT NULL,
    seq        BIGINT NOT NULL,
    prev_seal  TEXT   NOT NULL,
    action     TEXT   NOT NULL,
    seal       TEXT   NOT NULL,
    created_at TEXT   NOT NULL,
    PRIMARY KEY (tenant, seq)
);

CREATE TABLE IF NOT EXISTS policy (
    tenant     TEXT   NOT NULL,
    version    BIGINT NOT NULL,
    toml       TEXT   NOT NULL,
    proof_ref  TEXT   NOT NULL,
    created_at TEXT   NOT NULL,
    PRIMARY KEY (tenant, version)
);

CREATE INDEX IF NOT EXISTS idx_audit_tenant_created ON audit (tenant, created_at);
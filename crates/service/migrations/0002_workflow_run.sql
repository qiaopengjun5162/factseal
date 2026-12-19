-- 0002_workflow_run.sql —— WorkflowGuard 整体结论（幂等；PK(tenant, workflow_run_id)）
-- 与 SQLite 端同 schema、同幂等语义：同键 upsert 更新终态，不覆盖首次结论由 handler 层 get 保障。
CREATE TABLE IF NOT EXISTS workflow_run (
    tenant           TEXT   NOT NULL,
    workflow_run_id  TEXT   NOT NULL,
    overall_verdict  TEXT   NOT NULL,
    receipt_json     TEXT   NOT NULL,
    workflow_seal    TEXT   NOT NULL,
    anchor_len       BIGINT NOT NULL,
    anchor_head      TEXT   NOT NULL,
    created_at       TEXT   NOT NULL,
    PRIMARY KEY (tenant, workflow_run_id)
);
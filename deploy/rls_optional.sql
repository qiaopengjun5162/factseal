-- 可选：行级安全（RLS）纵深防御（24.1）。**默认不启用**。
-- 说明：应用层查询始终携带 `WHERE tenant = ...`（这是必须项）；RLS 仅作第二道防线。
-- 启用方式（手动，不经 sqlx::migrate! 自动执行，避免破坏默认路径）：
--   psql "$DATABASE_URL" -f deploy/rls_optional.sql
-- 启用后，每个连接须先设置会话变量，否则 RLS 会把查询过滤为空：
--   SET app.tenant = 'default';
-- 注意：连接池复用时应每请求 SET LOCAL app.tenant（事务内），或用带 SET 的连接钩子。

ALTER TABLE audit        ENABLE ROW LEVEL SECURITY;
ALTER TABLE policy       ENABLE ROW LEVEL SECURITY;
ALTER TABLE workflow_run ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS audit_tenant_isolation ON audit;
DROP POLICY IF EXISTS policy_tenant_isolation ON policy;
DROP POLICY IF EXISTS workflow_run_tenant_isolation ON workflow_run;

CREATE POLICY audit_tenant_isolation ON audit
    USING (tenant = current_setting('app.tenant', true));
CREATE POLICY policy_tenant_isolation ON policy
    USING (tenant = current_setting('app.tenant', true));
CREATE POLICY workflow_run_tenant_isolation ON workflow_run
    USING (tenant = current_setting('app.tenant', true));
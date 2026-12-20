-- 0004_workflow_run_steps_fp.sql —— run_id 绑定 steps 指纹（防同租户缓存复用绕过）
-- 语义：幂等命中时若请求 steps 指纹与已存不一致 → 409（fail-closed，绝不返回旧结论）。
ALTER TABLE workflow_run ADD COLUMN IF NOT EXISTS steps_fingerprint TEXT NOT NULL DEFAULT '';

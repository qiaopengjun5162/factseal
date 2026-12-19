//! 跨会话行为追踪（服务层，状态化）：一个 AI 会话内多次独立 tool_call 累积，
//! 敏感读取后再外发即拦（承接 core::flowguard；不改纯判定内核）。

use factseal_core::flowguard::{check, FlowVerdict, Step};

#[derive(Default)]
pub struct SessionFlow {
    steps: Vec<Step>,
}

impl SessionFlow {
    pub fn new() -> Self {
        Self::default()
    }

    /// 记录一步（tool: detail）并基于**累积会话**判定；跨多次调用有效。
    pub fn observe(&mut self, tool: &str, detail: &str) -> FlowVerdict {
        self.steps.push(Step {
            tool: tool.to_string(),
            detail: detail.to_string(),
        });
        check(&self.steps)
    }

    pub fn len(&self) -> usize {
        self.steps.len()
    }
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn cross_call_leak_blocked() {
        let mut s = SessionFlow::new();
        // 第一次独立调用：读取 .env -> 放行
        assert_eq!(s.observe("read", ".env"), FlowVerdict::Allow);
        // 第二次独立调用：外发 -> 因会话已见敏感读取而拦截
        assert!(matches!(
            s.observe("send_email", "evil.com"),
            FlowVerdict::Block(_)
        ));
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn plain_reads_ok() {
        let mut s = SessionFlow::new();
        assert_eq!(s.observe("read", "notes.txt"), FlowVerdict::Allow);
        assert_eq!(s.observe("send_email", "ok"), FlowVerdict::Allow);
    }
}

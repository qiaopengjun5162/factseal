//! 告警阈值评估（6.4）：纯函数、零依赖。基于指标快照判定四类告警。

/// 运行期指标快照（供告警评估）。
#[derive(Debug, Clone, Copy)]
pub struct MetricsSnapshot {
    pub allow: u64,
    pub block: u64,
    pub review: u64,
    pub storage_failures: u64,
    pub proof_failures: u64,
    pub hook_alive: u64,
    pub breaker_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    InterceptRateSpike,
    ProofFailure,
    HookDown,
    StorageUnavailable,
}

impl AlertKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AlertKind::InterceptRateSpike => "intercept_rate_spike",
            AlertKind::ProofFailure => "proof_failure",
            AlertKind::HookDown => "hook_down",
            AlertKind::StorageUnavailable => "storage_unavailable",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AlertConfig {
    pub intercept_rate_threshold: f64,
    pub min_sample: u64,
    pub proof_failure_threshold: u64,
    pub storage_failure_threshold: u64,
}

impl Default for AlertConfig {
    fn default() -> Self {
        Self {
            intercept_rate_threshold: 0.5,
            min_sample: 20,
            proof_failure_threshold: 1,
            storage_failure_threshold: 1,
        }
    }
}

/// 评估快照，返回触发的告警集合（空 = 正常）。
pub fn evaluate(s: &MetricsSnapshot, c: &AlertConfig) -> Vec<AlertKind> {
    let mut out = Vec::new();
    let total = s.allow + s.block + s.review;
    // 拦截率骤升：样本足够且 block 占比达阈值
    if total >= c.min_sample {
        let rate = s.block as f64 / total as f64;
        if rate >= c.intercept_rate_threshold {
            out.push(AlertKind::InterceptRateSpike);
        }
    }
    // 证明失败
    if c.proof_failure_threshold > 0 && s.proof_failures >= c.proof_failure_threshold {
        out.push(AlertKind::ProofFailure);
    }
    // 钩子失效
    if s.hook_alive == 0 {
        out.push(AlertKind::HookDown);
    }
    // 存储不可用（失败达阈值或熔断打开）
    if (c.storage_failure_threshold > 0 && s.storage_failures >= c.storage_failure_threshold)
        || s.breaker_open
    {
        out.push(AlertKind::StorageUnavailable);
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn clear() -> MetricsSnapshot {
        MetricsSnapshot {
            allow: 100,
            block: 0,
            review: 0,
            storage_failures: 0,
            proof_failures: 0,
            hook_alive: 1,
            breaker_open: false,
        }
    }

    #[test]
    fn no_alert_when_healthy() {
        assert!(evaluate(&clear(), &AlertConfig::default()).is_empty());
    }

    #[test]
    fn intercept_rate_spike_needs_min_sample() {
        // 样本不足（<20）：即便 100% block 也不触发
        let small = MetricsSnapshot {
            block: 5,
            ..clear()
        };
        assert!(!evaluate(&small, &AlertConfig::default()).contains(&AlertKind::InterceptRateSpike));
        // 样本足够且 block 占比 60% ≥ 0.5
        let big = MetricsSnapshot {
            allow: 40,
            block: 60,
            review: 0,
            ..clear()
        };
        assert!(evaluate(&big, &AlertConfig::default()).contains(&AlertKind::InterceptRateSpike));
    }

    #[test]
    fn proof_failure_triggers() {
        let s = MetricsSnapshot {
            proof_failures: 1,
            ..clear()
        };
        assert_eq!(
            evaluate(&s, &AlertConfig::default()),
            vec![AlertKind::ProofFailure]
        );
    }

    #[test]
    fn hook_down_triggers() {
        let s = MetricsSnapshot {
            hook_alive: 0,
            ..clear()
        };
        assert!(evaluate(&s, &AlertConfig::default()).contains(&AlertKind::HookDown));
    }

    #[test]
    fn storage_unavailable_by_failures_or_breaker() {
        let by_fail = MetricsSnapshot {
            storage_failures: 1,
            ..clear()
        };
        assert!(
            evaluate(&by_fail, &AlertConfig::default()).contains(&AlertKind::StorageUnavailable)
        );
        let by_open = MetricsSnapshot {
            breaker_open: true,
            ..clear()
        };
        assert!(
            evaluate(&by_open, &AlertConfig::default()).contains(&AlertKind::StorageUnavailable)
        );
    }
}

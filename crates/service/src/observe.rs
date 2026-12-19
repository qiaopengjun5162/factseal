//! 可观测性与保护原语（18.2/18.5）：轻量指标（原子计数）+ 固定窗口限流。零外部依赖。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// 进程级指标（原子计数，Prometheus 文本导出）。
#[derive(Default)]
pub struct Metrics {
    pub requests_total: AtomicU64,
    pub circuit_open_total: AtomicU64,
    pub short_circuit_total: AtomicU64,
    pub storage_failures_total: AtomicU64,
    /// 0=closed / 1=open / 2=half-open
    pub breaker_state: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Prometheus 文本格式。
    pub fn to_prometheus(&self) -> String {
        let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
        format!(
            "# TYPE factseal_requests_total counter\nfactseal_requests_total {}\n\
             # TYPE factseal_circuit_open_total counter\nfactseal_circuit_open_total {}\n\
             # TYPE factseal_short_circuit_total counter\nfactseal_short_circuit_total {}\n\
             # TYPE factseal_storage_failures_total counter\nfactseal_storage_failures_total {}\n\
             # TYPE factseal_breaker_state gauge\nfactseal_breaker_state {}\n",
            g(&self.requests_total),
            g(&self.circuit_open_total),
            g(&self.short_circuit_total),
            g(&self.storage_failures_total),
            g(&self.breaker_state)
        )
    }
}

/// 固定窗口限流：窗口内超过 `limit` 即返回 false，调用方应回 429（fail-closed，不判定）。
pub struct RateLimiter {
    limit: u32,
    window_secs: u64,
    inner: Mutex<(Instant, u32)>,
}

impl RateLimiter {
    pub fn new(limit: u32, window_secs: u64) -> Self {
        Self {
            limit,
            window_secs,
            inner: Mutex::new((Instant::now(), 0)),
        }
    }

    pub fn check(&self) -> bool {
        let mut g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let (start, count) = &mut *g;
        if start.elapsed().as_secs() >= self.window_secs {
            *start = Instant::now();
            *count = 0;
        }
        if *count < self.limit {
            *count += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn rate_limiter_rejects_over_limit() {
        let rl = RateLimiter::new(2, 60);
        assert!(rl.check());
        assert!(rl.check());
        assert!(!rl.check());
    }

    #[test]
    fn metrics_prometheus_contains_fields() {
        let m = Metrics::new();
        m.requests_total.fetch_add(3, Ordering::Relaxed);
        let s = m.to_prometheus();
        assert!(s.contains("factseal_requests_total 3"));
        assert!(s.contains("factseal_breaker_state"));
    }
}

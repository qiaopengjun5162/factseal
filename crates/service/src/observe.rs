//! 可观测性与保护原语（6.2/6.3/18.2/18.5）：指标（原子计数 + 延迟直方图）+ 固定窗口限流。零外部依赖。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// 延迟直方图桶上界（毫秒，累积）。
pub const LATENCY_BUCKETS_MS: [u64; 6] = [1, 5, 10, 50, 100, 500];

/// 进程级指标（原子计数，Prometheus 文本导出）。
pub struct Metrics {
    pub requests_total: AtomicU64,
    pub circuit_open_total: AtomicU64,
    pub short_circuit_total: AtomicU64,
    pub storage_failures_total: AtomicU64,
    /// 证明失败计数（供告警 6.4）
    pub proof_failures_total: AtomicU64,
    /// 0=closed / 1=open / 2=half-open
    pub breaker_state: AtomicU64,
    /// 判定分布（判定量/拦截率来源）
    pub verdict_allow: AtomicU64,
    pub verdict_block: AtomicU64,
    pub verdict_review: AtomicU64,
    /// 错误分类
    pub errors_4xx: AtomicU64,
    pub errors_5xx: AtomicU64,
    /// 钩子/服务存活（就绪探针置 1，未就绪置 0）
    pub hook_alive: AtomicU64,
    /// 延迟直方图（各桶累积计数）
    pub latency_buckets: Vec<AtomicU64>,
    pub latency_count: AtomicU64,
    pub latency_sum_ms: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            requests_total: AtomicU64::new(0),
            circuit_open_total: AtomicU64::new(0),
            short_circuit_total: AtomicU64::new(0),
            storage_failures_total: AtomicU64::new(0),
            proof_failures_total: AtomicU64::new(0),
            breaker_state: AtomicU64::new(0),
            verdict_allow: AtomicU64::new(0),
            verdict_block: AtomicU64::new(0),
            verdict_review: AtomicU64::new(0),
            errors_4xx: AtomicU64::new(0),
            errors_5xx: AtomicU64::new(0),
            hook_alive: AtomicU64::new(1),
            latency_buckets: LATENCY_BUCKETS_MS
                .iter()
                .map(|_| AtomicU64::new(0))
                .collect(),
            latency_count: AtomicU64::new(0),
            latency_sum_ms: AtomicU64::new(0),
        }
    }

    /// 记录一次请求延迟（ms）到直方图（累积桶 + count + sum）。
    pub fn observe_latency(&self, ms: u64) {
        for (i, bound) in LATENCY_BUCKETS_MS.iter().enumerate() {
            if ms <= *bound {
                self.latency_buckets[i].fetch_add(1, Ordering::Relaxed);
            }
        }
        self.latency_count.fetch_add(1, Ordering::Relaxed);
        self.latency_sum_ms.fetch_add(ms, Ordering::Relaxed);
    }

    /// 记录判定分布（allow/block/review）。
    pub fn record_verdict(&self, tag: &str) {
        let c = match tag {
            "allow" => &self.verdict_allow,
            "block" => &self.verdict_block,
            "review" => &self.verdict_review,
            _ => return,
        };
        c.fetch_add(1, Ordering::Relaxed);
    }

    /// 记录 HTTP 错误分类。
    pub fn record_status(&self, code: u16) {
        if (400..500).contains(&code) {
            self.errors_4xx.fetch_add(1, Ordering::Relaxed);
        } else if code >= 500 {
            self.errors_5xx.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Prometheus 文本格式。
    pub fn to_prometheus(&self) -> String {
        let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
        let mut s = String::new();
        let mut counter = |name: &str, help: &str, v: u64| {
            s.push_str(&format!(
                "# HELP {name} {help}\n# TYPE {name} counter\n{name} {v}\n"
            ));
        };
        counter(
            "factseal_requests_total",
            "HTTP 请求数",
            g(&self.requests_total),
        );
        counter(
            "factseal_verdict_allow_total",
            "allow 判定数",
            g(&self.verdict_allow),
        );
        counter(
            "factseal_verdict_block_total",
            "block 判定数",
            g(&self.verdict_block),
        );
        counter(
            "factseal_verdict_review_total",
            "review 判定数",
            g(&self.verdict_review),
        );
        counter(
            "factseal_circuit_open_total",
            "熔断打开次数",
            g(&self.circuit_open_total),
        );
        counter(
            "factseal_short_circuit_total",
            "熔断短路次数",
            g(&self.short_circuit_total),
        );
        counter(
            "factseal_storage_failures_total",
            "存储失败次数",
            g(&self.storage_failures_total),
        );
        counter(
            "factseal_errors_4xx_total",
            "4xx 错误数",
            g(&self.errors_4xx),
        );
        counter(
            "factseal_errors_5xx_total",
            "5xx 错误数",
            g(&self.errors_5xx),
        );
        counter(
            "factseal_proof_failures_total",
            "证明失败数",
            g(&self.proof_failures_total),
        );
        s.push_str(&format!(
            "# HELP factseal_breaker_state 熔断状态(0 closed/1 open/2 half-open)\n# TYPE factseal_breaker_state gauge\nfactseal_breaker_state {}\n",
            g(&self.breaker_state)
        ));
        s.push_str(&format!(
            "# HELP factseal_hook_alive 钩子/服务存活\n# TYPE factseal_hook_alive gauge\nfactseal_hook_alive {}\n",
            g(&self.hook_alive)
        ));
        s.push_str("# TYPE factseal_latency_ms histogram\n");
        for (i, bound) in LATENCY_BUCKETS_MS.iter().enumerate() {
            s.push_str(&format!(
                "factseal_latency_ms_bucket{{le=\"{bound}\"}} {}\n",
                g(&self.latency_buckets[i])
            ));
        }
        s.push_str(&format!(
            "factseal_latency_ms_bucket{{le=\"+Inf\"}} {}\n",
            g(&self.latency_count)
        ));
        s.push_str(&format!(
            "factseal_latency_ms_sum {}\nfactseal_latency_ms_count {}\n",
            g(&self.latency_sum_ms),
            g(&self.latency_count)
        ));
        s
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
        m.record_verdict("block");
        m.record_status(503);
        m.observe_latency(5);
        let s = m.to_prometheus();
        assert!(s.contains("factseal_requests_total 3"));
        assert!(s.contains("factseal_verdict_block_total 1"));
        assert!(s.contains("factseal_errors_5xx_total 1"));
        assert!(s.contains("factseal_latency_ms_bucket"));
        assert!(s.contains("factseal_breaker_state"));
    }
}

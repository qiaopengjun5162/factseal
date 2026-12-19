//! 服务层熔断器（18.5）：**纯 Rust 状态机、零外部依赖**，仅借 pg-mcp 的熔断范式（不搬代码）。
//!
//! 核心安全不变量：熔断短路**永不产出 allow** —— `FailClosedVerdict` 只有 `Review/Block`
//! 两个变体，编译期即排除 allow。熔断只在服务可用性层，不触碰 `core::decide` 判定语义。

use std::time::{Duration, Instant};

/// 熔断打开时对外给出的**非 allow** 判定（类型层排除 allow）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailClosedVerdict {
    Review,
    Block,
}

impl FailClosedVerdict {
    pub fn tag(self) -> &'static str {
        match self {
            FailClosedVerdict::Review => "review",
            FailClosedVerdict::Block => "block",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

/// 准入结果：放行（继续走存储/判定）或短路（fail-closed 判定，绝不 allow）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Proceed,
    ShortCircuit(FailClosedVerdict),
}

#[derive(Debug, Clone)]
pub struct BreakerConfig {
    pub failure_threshold: u32,
    pub open_cooldown: Duration,
    pub half_open_max_probes: u32,
    pub half_open_success_threshold: u32,
    pub open_verdict: FailClosedVerdict,
}

impl Default for BreakerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 5,
            open_cooldown: Duration::from_secs(30),
            half_open_max_probes: 3,
            half_open_success_threshold: 2,
            open_verdict: FailClosedVerdict::Review,
        }
    }
}

/// 三态熔断器（时钟由调用方注入，便于确定性测试）。
pub struct CircuitBreaker {
    cfg: BreakerConfig,
    state: CircuitState,
    failure_streak: u32,
    opened_at: Option<Instant>,
    probes: u32,
    probe_successes: u32,
}

impl CircuitBreaker {
    pub fn new(cfg: BreakerConfig) -> Self {
        Self {
            cfg,
            state: CircuitState::Closed,
            failure_streak: 0,
            opened_at: None,
            probes: 0,
            probe_successes: 0,
        }
    }

    pub fn state(&self) -> CircuitState {
        self.state
    }
    pub fn failure_streak(&self) -> u32 {
        self.failure_streak
    }

    fn cooldown_elapsed(&self, now: Instant) -> bool {
        self.opened_at
            .map(|t| now.duration_since(t) >= self.cfg.open_cooldown)
            .unwrap_or(true)
    }

    /// 准入判断：closed 放行；open 冷却未到直接短路（fail-closed），冷却到转 half-open 探测。
    pub fn allow(&mut self, now: Instant) -> Admission {
        match self.state {
            CircuitState::Closed => Admission::Proceed,
            CircuitState::Open => {
                if self.cooldown_elapsed(now) {
                    self.state = CircuitState::HalfOpen;
                    self.probes = 0;
                    self.probe_successes = 0;
                    self.try_probe(now)
                } else {
                    Admission::ShortCircuit(self.cfg.open_verdict)
                }
            }
            CircuitState::HalfOpen => self.try_probe(now),
        }
    }

    fn try_probe(&mut self, now: Instant) -> Admission {
        if self.probes >= self.cfg.half_open_max_probes {
            // 探测配额耗尽仍未确认恢复 → 回 open 并短路（fail-closed）。
            self.trip_open(now);
            Admission::ShortCircuit(self.cfg.open_verdict)
        } else {
            self.probes += 1;
            Admission::Proceed
        }
    }

    /// 下游调用成功。
    pub fn on_success(&mut self, now: Instant) {
        match self.state {
            CircuitState::Closed => self.failure_streak = 0,
            CircuitState::HalfOpen => {
                self.probe_successes += 1;
                if self.probe_successes >= self.cfg.half_open_success_threshold {
                    self.close();
                }
            }
            CircuitState::Open => {}
        }
        let _ = now;
    }

    /// 下游调用失败。
    pub fn on_failure(&mut self, now: Instant) {
        match self.state {
            CircuitState::Closed => {
                self.failure_streak += 1;
                if self.failure_streak >= self.cfg.failure_threshold {
                    self.trip_open(now);
                }
            }
            CircuitState::HalfOpen => self.trip_open(now),
            CircuitState::Open => {}
        }
    }

    fn trip_open(&mut self, now: Instant) {
        self.state = CircuitState::Open;
        self.opened_at = Some(now);
        self.failure_streak = 0;
        self.probes = 0;
        self.probe_successes = 0;
    }

    fn close(&mut self) {
        self.state = CircuitState::Closed;
        self.failure_streak = 0;
        self.opened_at = None;
        self.probes = 0;
        self.probe_successes = 0;
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn cfg() -> BreakerConfig {
        BreakerConfig {
            failure_threshold: 3,
            open_cooldown: Duration::from_secs(10),
            half_open_max_probes: 3,
            half_open_success_threshold: 2,
            open_verdict: FailClosedVerdict::Review,
        }
    }

    #[test]
    fn starts_closed_and_proceeds() {
        let mut b = CircuitBreaker::new(cfg());
        let t = Instant::now();
        assert_eq!(b.state(), CircuitState::Closed);
        assert_eq!(b.allow(t), Admission::Proceed);
    }

    #[test]
    fn trips_open_after_threshold() {
        let mut b = CircuitBreaker::new(cfg());
        let t = Instant::now();
        b.on_failure(t);
        b.on_failure(t);
        assert_eq!(b.state(), CircuitState::Closed);
        b.on_failure(t);
        assert_eq!(b.state(), CircuitState::Open);
        // open 期准入一律短路为 Review（绝不 allow）
        assert_eq!(
            b.allow(t),
            Admission::ShortCircuit(FailClosedVerdict::Review)
        );
    }

    #[test]
    fn fail_closed_verdict_never_allow() {
        for v in [FailClosedVerdict::Review, FailClosedVerdict::Block] {
            assert_ne!(v.tag(), "allow");
        }
    }

    #[test]
    fn stays_open_during_cooldown() {
        let mut b = CircuitBreaker::new(cfg());
        let t = Instant::now();
        for _ in 0..3 {
            b.on_failure(t);
        }
        assert_eq!(
            b.allow(t + Duration::from_secs(5)),
            Admission::ShortCircuit(FailClosedVerdict::Review)
        );
        assert_eq!(
            b.allow(t + Duration::from_secs(9)),
            Admission::ShortCircuit(FailClosedVerdict::Review)
        );
    }

    #[test]
    fn half_open_probe_success_recovers() {
        let mut b = CircuitBreaker::new(cfg());
        let t = Instant::now();
        for _ in 0..3 {
            b.on_failure(t);
        }
        let t2 = t + Duration::from_secs(10);
        // 冷却到 → 进入 half-open 并放行一次探测
        assert_eq!(b.allow(t2), Admission::Proceed);
        assert_eq!(b.state(), CircuitState::HalfOpen);
        b.on_success(t2);
        b.on_success(t2);
        assert_eq!(b.state(), CircuitState::Closed);
        assert_eq!(b.allow(t2), Admission::Proceed);
    }

    #[test]
    fn half_open_failure_reopens() {
        let mut b = CircuitBreaker::new(cfg());
        let t = Instant::now();
        for _ in 0..3 {
            b.on_failure(t);
        }
        let t2 = t + Duration::from_secs(10);
        assert_eq!(b.allow(t2), Admission::Proceed);
        b.on_failure(t2);
        assert_eq!(b.state(), CircuitState::Open);
        // 刚回 open（opened_at=t2），冷却未到仍短路
        assert_eq!(
            b.allow(t2),
            Admission::ShortCircuit(FailClosedVerdict::Review)
        );
    }

    #[test]
    fn probe_budget_exhausted_reopens() {
        let mut c = cfg();
        c.half_open_max_probes = 1;
        c.half_open_success_threshold = 99;
        let mut b = CircuitBreaker::new(c);
        let t = Instant::now();
        for _ in 0..3 {
            b.on_failure(t);
        }
        let t2 = t + Duration::from_secs(10);
        assert_eq!(b.allow(t2), Admission::Proceed); // 唯一一次探测
                                                     // 探测未成功、配额用尽 → 回 open 短路
        assert_eq!(
            b.allow(t2),
            Admission::ShortCircuit(FailClosedVerdict::Review)
        );
        assert_eq!(b.state(), CircuitState::Open);
    }

    #[test]
    fn open_verdict_configurable_to_block() {
        let mut c = cfg();
        c.open_verdict = FailClosedVerdict::Block;
        let mut b = CircuitBreaker::new(c);
        let t = Instant::now();
        for _ in 0..3 {
            b.on_failure(t);
        }
        assert_eq!(
            b.allow(t),
            Admission::ShortCircuit(FailClosedVerdict::Block)
        );
    }

    #[test]
    fn success_resets_failure_streak() {
        let mut b = CircuitBreaker::new(cfg());
        let t = Instant::now();
        b.on_failure(t);
        b.on_failure(t);
        b.on_success(t); // 归零
        b.on_failure(t);
        b.on_failure(t);
        assert_eq!(b.state(), CircuitState::Closed); // 仅 2 连败，未达阈值 3
        assert_eq!(b.failure_streak(), 2);
    }
}

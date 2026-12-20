//! 生产服务层骨架（P1）。**允许引入依赖**；核心 `core`/`evidence` 不得反向依赖本层。
//! 由 `just check-arch` 机器守护这条边界。各模块在 P1 逐步填充。
#![forbid(unsafe_code)]
pub mod alerts;
pub mod auth;
pub mod capability;
pub mod credentials;
pub mod export;
pub mod flow_session;
pub mod install;
pub mod observe;
pub mod resilience;

pub mod server;
pub mod signing;
pub mod storage;
pub mod store;
pub mod workflow;

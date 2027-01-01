//! # Metrics::GetMetrics: the global collector handle
//!
//! ## Contract
//!
//! - `Fn() -> &'static MetricsCollector`: returns the process-wide collector,
//!   creating it with `MetricsCollector::default` on first call.
//! - `MUST` return the same collector on every call (mechanism:
//!   `OnceLock::get_or_init` in `Instance::Const`).
//!
//! ## Limits
//!
//! - The collector is never reset or replaced once created.
//! - `MetricsCollector::default` is used, not `MetricsCollector::new`, so no
//!   initialisation log line is emitted here.

pub mod Initialize;

pub mod Instance;

/// Return the process-wide collector, creating it with
/// `MetricsCollector::default` on first call.
pub fn Fn() -> &'static MetricsCollector {

	Instance::Const.get_or_init(|| MetricsCollector::default())
}

use crate::Metrics::MetricsCollector::MetricsMetricsCollector as MetricsCollector;

//! # Metrics::GetMetrics: the global collector handle
//!
//! ## What this is
//!
//! Returns the process-wide metrics collector, creating it on first call.
//!
//! ## What it refuses
//!
//! - A per-call collector: the instance is held once, so two call sites always
//!   see the same counters.

use crate::Metrics::MetricsCollector::MetricsCollector;

pub mod Initialize;

pub mod Instance;

pub fn Fn() -> &'static MetricsCollector {
	Instance::Const.get_or_init(|| MetricsCollector::default())
}

//! # Metrics::MetricGuard: a counter with a ceiling
//!
//! ## Contract
//!
//! - `MetricGuard { current, max }`: a counter paired with its ceiling.
//! - `MetricGuard::new(<Current>, <Max>) -> Self`: stores both values.
//! - `increment(&mut self) -> bool`: adds 1 while `current <
//!   max.saturating_sub(1)`; otherwise logs an overflow warning on tag
//!   `metrics`, resets `current` to 0, and returns `true`.
//! - `MUST` return `true` in both branches.
//!
//! ## Limits
//!
//! - It wraps rather than saturates: reaching the ceiling resets `current` to 0
//!   and the increment is lost.
//! - The last allowed value is `max - 1`; with `max` of 0 every call resets
//!   `current` to 0.
//! - The return value carries no overflow signal, so a caller cannot tell an
//!   increment from a reset.

pub mod New;

pub mod Increment;

/// Counter with a ceiling that resets to zero on overflow.
pub(crate) struct MetricsMetricGuard {
	/// Current counter value.
	pub(crate) current: u64,

	/// Ceiling; `increment` resets `current` to 0 when it is reached.
	pub(crate) max: u64,
}

use crate::dev_log;

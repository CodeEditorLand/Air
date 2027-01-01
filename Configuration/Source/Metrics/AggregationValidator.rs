//! # Metrics::AggregationValidator: whether a sample may be aggregated
//!
//! ## Contract
//!
//! - `AggregationValidator { last_timestamp, validation_window }`: time of the
//!   last accepted sample and the window that must elapse before a warning.
//! - `AggregationValidator::new(<WindowSecs>) -> Self`: sets `last_timestamp`
//!   to now and `validation_window` to `<WindowSecs>`.
//! - `validate(&mut self) -> std::result::Result<(), String>`: logs a warning
//!   on tag `metrics` and resets `last_timestamp` when more than
//!   `validation_window` has elapsed; returns `Ok(())` in both branches.
//! - `MUST` return `Ok(())`; the `Result` has no `Err` arm.
//!
//! ## Limits
//!
//! - Nothing is rejected: a sample inside the window is accepted exactly like
//!   one outside it, so this type cannot prevent a double count.
//! - The window is measured from `last_timestamp`, which only `new` and the
//!   expired-window branch write.

pub mod New;

pub mod Validate;

/// Time of the last accepted sample and the window checked by `validate`.
#[derive(Debug)]
pub(crate) struct MetricsAggregationValidator {
	/// Monotonic uptime of the last accepted sample.
	pub(crate) last_timestamp: Duration,

	/// Monotonic clock the window is measured on.
	pub(crate) Clock: Hosted::Time::System_Clock,

	/// Window after which `validate` warns and resets `last_timestamp`.
	pub(crate) validation_window: Duration,
}

use std::time::{Duration, Instant};

use crate::dev_log;

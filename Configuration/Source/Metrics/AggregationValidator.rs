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

use std::time::{Duration, Instant};

use crate::dev_log;

/// Time of the last accepted sample and the window checked by `validate`.
#[derive(Debug)]
pub(crate) struct AggregationValidator {

	/// Time of the last accepted sample.
	pub(crate) last_timestamp:Instant,

	/// Window after which `validate` warns and resets `last_timestamp`.
	pub(crate) validation_window:Duration,
}

impl AggregationValidator {

	/// Create a validator whose window is `validation_window_secs` seconds
	/// and whose `last_timestamp` is now.
	pub(crate) fn new(validation_window_secs:u64) -> Self {
		Self {
			last_timestamp:Instant::now(),

			validation_window:Duration::from_secs(validation_window_secs),
		}
	}

	/// Log a warning and reset `last_timestamp` when more than
	/// `validation_window` has elapsed; always returns `Ok(())`.
	pub(crate) fn validate(&mut self) -> std::result::Result<(), String> {
		let now = Instant::now();

		if now.duration_since(self.last_timestamp) > self.validation_window {
			dev_log!(
				"metrics",

				"warn: [Metrics] Aggregation outside validation window, \
				 resetting"
			);

			self.last_timestamp = now;

			Ok(())
		} else {
			Ok(())
		}
	}
}

//! # Metrics::AggregationValidator::Validate: log a warning and reset `last_timestamp` when more than `validation_window` has elapsed; always returns `Ok(())`

impl MetricsAggregationValidator {
	/// Log a warning and reset `last_timestamp` when more than
	/// `validation_window` has elapsed; always returns `Ok(())`.
	pub(crate) fn validate(&mut self) -> std::result::Result<(), String> {
		let now = self.Clock.Uptime();

		if now.saturating_sub(self.last_timestamp) > self.validation_window {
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

use std::time::{Duration, Instant};

use crate::{
	Metrics::AggregationValidator::MetricsAggregationValidator,
	dev_log,
};

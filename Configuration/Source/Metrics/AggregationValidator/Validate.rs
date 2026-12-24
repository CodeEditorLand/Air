impl Struct {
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

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Metrics::AggregationValidator::Struct;

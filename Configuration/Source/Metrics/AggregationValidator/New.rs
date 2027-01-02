//! # Metrics::AggregationValidator::New: create a validator whose window is `validation_window_secs` seconds and whose `last_timestamp` is now

impl MetricsAggregationValidator {
	/// Create a validator whose window is `validation_window_secs` seconds
	/// and whose `last_timestamp` is now.
	pub(crate) fn new(validation_window_secs: u64) -> Self {
		let Clock = Hosted::Time::System_Clock::New();

		Self {
			last_timestamp: Clock.Uptime(),

			validation_window: Duration::from_secs(validation_window_secs),

			Clock,
		}
	}
}

use std::time::{Duration, Instant};

use crate::{
	Metrics::AggregationValidator::MetricsAggregationValidator,
	dev_log,
};

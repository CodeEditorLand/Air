impl Struct {
	/// Create a validator whose window is `validation_window_secs` seconds
	/// and whose `last_timestamp` is now.
	pub(crate) fn new(validation_window_secs:u64) -> Self {
		Self {
			last_timestamp:Instant::now(),

			validation_window:Duration::from_secs(validation_window_secs),
		}
	}
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Metrics::AggregationValidator::Struct;

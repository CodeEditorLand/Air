impl Struct {
	/// Minimum of `operation_timeout` and remaining deadline time.
	pub fn RemainingTimeout(&self) -> Duration {
		match self.remaining() {
			Some(remaining) => self.operation_timeout.min(remaining),

			None => self.operation_timeout,
		}
	}
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

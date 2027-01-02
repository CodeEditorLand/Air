//! # LibraryAir::Resilience::Timeout::Remaining::RemainingTimeout: minimum of `operation_timeout` and remaining deadline time

impl ResilienceTimeout {
	/// Minimum of `operation_timeout` and remaining deadline time.
	pub fn RemainingTimeout(&self) -> Duration {
		match self.remaining() {
			Some(remaining) => self.operation_timeout.min(remaining),

			None => self.operation_timeout,
		}
	}
}

use std::time::{Duration, Instant};

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};

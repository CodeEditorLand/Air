impl Struct {
	/// Create with both a global deadline and an operation timeout.
	pub fn WithDeadline(
		global_deadline:Instant,

		operation_timeout:Duration,
	) -> Self {
		Self { global_deadline:Some(global_deadline), operation_timeout }
	}
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

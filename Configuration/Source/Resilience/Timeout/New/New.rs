impl Struct {
	/// Create with an operation-scoped timeout and no global deadline.
	pub fn new(operation_timeout:Duration) -> Self {
		Self { global_deadline:None, operation_timeout }
	}
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

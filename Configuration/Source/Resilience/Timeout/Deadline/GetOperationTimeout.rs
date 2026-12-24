use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

impl Struct {
	/// Return the operation timeout.
	pub fn GetOperationTimeout(&self) -> Duration { self.operation_timeout }
}

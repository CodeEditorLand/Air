impl Struct {
	/// Return the global deadline, or `None` when none is set.
	pub fn GetGlobalDeadline(&self) -> Option<Instant> { self.global_deadline }
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

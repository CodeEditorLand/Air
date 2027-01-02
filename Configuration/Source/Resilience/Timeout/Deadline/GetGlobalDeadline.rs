//! # LibraryAir::Resilience::Timeout::Deadline::GetGlobalDeadline: return the global deadline as a monotonic uptime reading, or `None` when none is set

impl ResilienceTimeout {
	/// Return the global deadline as a monotonic uptime reading, or `None`
	/// when none is set.
	pub fn GetGlobalDeadline(&self) -> Option<Duration> { self.global_deadline }
}

use std::time::Duration;

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};

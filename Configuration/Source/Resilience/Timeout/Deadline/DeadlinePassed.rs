impl Struct {
	/// `true` when the global deadline has passed.
	pub fn DeadlinePassed(&self) -> bool {
		self.global_deadline
			.map_or(false, |deadline| Instant::now() >= deadline)
	}
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

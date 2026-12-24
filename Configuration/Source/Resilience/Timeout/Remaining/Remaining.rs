use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

impl Struct {
	/// Time remaining until the global deadline, or `None` if none is set;
	/// returns `Some(0)` once the deadline has passed.
	pub fn remaining(&self) -> Option<Duration> {
		self.global_deadline.map(|deadline| {
			deadline
				.checked_duration_since(Instant::now())
				.unwrap_or(Duration::from_secs(0))
		})
	}
}

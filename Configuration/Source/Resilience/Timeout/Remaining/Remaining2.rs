impl Struct {
	/// Panic-safe `remaining()`. Returns `None` on panic (fail-open).
	pub fn Remaining(&self) -> Option<Duration> {
		std::panic::catch_unwind(|| self.remaining()).unwrap_or_else(|e| {
			dev_log!(
				"resilience",
				"error: [TimeoutManager] Panic in Remaining: {:?}",
				e
			);

			None
		})
	}
}

use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

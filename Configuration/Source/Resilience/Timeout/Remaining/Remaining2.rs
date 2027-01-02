//! # LibraryAir::Resilience::Timeout::Remaining::Remaining2: panic-safe `remaining()`

impl ResilienceTimeout {
	/// Panic-safe `remaining()`. Returns `None` on panic (fail-open).
	pub fn Remaining(&self) -> Option<Duration> {
		std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			self.remaining()
		}))
		.unwrap_or_else(|e| {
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

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};

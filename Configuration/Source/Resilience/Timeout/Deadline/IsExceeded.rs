impl Struct {

	/// Panic-safe `DeadlinePassed()`. Returns `true` on panic (fail-safe).
	pub fn IsExceeded(&self) -> bool {
		std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			self.DeadlinePassed()
		}))
		.unwrap_or_else(|e| {
			dev_log!(
				"resilience",

				"error: [TimeoutManager] Panic in IsExceeded: {:?}",

				e
			);

			true
		})
	}
}

use std::time::{Duration, Instant};

use crate::{Resilience::Timeout::Struct, dev_log};

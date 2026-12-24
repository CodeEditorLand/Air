use std::time::{Duration, Instant};
use crate::dev_log;
use crate::Resilience::Timeout::Struct;

impl Struct {
	/// Panic-safe `RemainingTimeout()`. Falls back to 30 s on invalid/panic.
	pub fn EffectiveTimeout(&self) -> Duration {
		std::panic::catch_unwind(|| {
			let timeout = self.RemainingTimeout();

			A!(Take_Ok_Or(
				Self::ValidateTimeoutResult(timeout),
				valid_timeout,
				_,
				Duration::from_secs(30)
			))
		})
		.unwrap_or_else(|e| {
			dev_log!(
				"resilience",
				"error: [TimeoutManager] Panic in EffectiveTimeout: {:?}",
				e
			);

			Duration::from_secs(30)
		})
	}
}

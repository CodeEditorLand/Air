impl Struct {
	/// Validate state consistency across all counters.
	///
	/// # Errors
	///
	/// Returns `Err` when the state is `Closed` with non-zero successes or
	/// `HalfOpen` with successes at or above `SuccessThreshold`.
	pub async fn ValidateState(&self) -> Result<(), String> {
		let state = *self.State.read().await;

		let failures = self.FailureCount.load(Ordering::Acquire);

		let successes = self.SuccessCount.load(Ordering::Acquire);

		match state {
			CircuitState::Closed => {
				if successes != 0 {
					return Err(format!(
						"Inconsistent state: Closed but has {} successes",
						successes
					));
				}

				if failures >= self.Config.FailureThreshold {
					dev_log!(
						"resilience",
						"warn: [CircuitBreaker] State inconsistency: Closed \
						 but failure count ({}) >= threshold ({})",
						failures,
						self.Config.FailureThreshold
					);
				}
			},

			CircuitState::Open => {
				if failures < self.Config.FailureThreshold {
					dev_log!(
						"resilience",
						"warn: [CircuitBreaker] State inconsistency: Open but \
						 failure count ({}) < threshold ({})",
						failures,
						self.Config.FailureThreshold
					);
				}
			},

			CircuitState::HalfOpen => {
				if successes >= self.Config.SuccessThreshold {
					return Err(format!(
						"Inconsistent state: HalfOpen but has {} successes \
						 (should be Closed)",
						successes
					));
				}
			},
		}

		Ok(())
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::{Duration, Instant},
};
use tokio::sync::{RwLock, broadcast};
use crate::dev_log;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitEvent::Struct as CircuitEvent;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::CircuitBreaker::Struct;

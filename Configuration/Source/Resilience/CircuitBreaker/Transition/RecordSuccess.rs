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

impl Struct {
	/// Record a successful call; resets failures in `Closed` and closes the
	/// circuit from `HalfOpen` at `SuccessThreshold`.
	pub async fn RecordSuccess(&self) {
		let state = self.GetState().await;

		match state {
			CircuitState::Closed => {
				// Reset counters
				self.FailureCount.store(0, Ordering::Release);
			},

			CircuitState::HalfOpen => {
				// Increment success count
				let Count =
					self.SuccessCount.fetch_add(1, Ordering::AcqRel) + 1;

				if Count >= self.Config.SuccessThreshold {
					// Close the circuit
					let _ = self
						.TransitionState(
							CircuitState::Closed,
							"Success threshold reached",
						)
						.await;

					self.FailureCount.store(0, Ordering::Release);

					self.SuccessCount.store(0, Ordering::Release);
				}
			},

			_ => {},
		}
	}
}

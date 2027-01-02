//! # LibraryAir::Resilience::CircuitBreaker::Transition::RecordSuccess: record a successful call; resets failures in `Closed` and closes the circuit from `HalfOpen` at `SuccessThreshold`

impl ResilienceCircuitBreaker {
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

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::{Duration, Instant},
};

use tokio::sync::{RwLock, broadcast};

use crate::{
	Resilience::{
		CircuitBreaker::ResilienceCircuitBreaker,
		CircuitBreakerConfig::CircuitBreakerConfiguration as CircuitBreakerConfig,
		CircuitEvent::ResilienceCircuitEvent as CircuitEvent,
		CircuitState::ResilienceCircuitState as CircuitState,
		CircuitStatistics::ResilienceCircuitStatistics as CircuitStatistics,
	},
	dev_log,
};

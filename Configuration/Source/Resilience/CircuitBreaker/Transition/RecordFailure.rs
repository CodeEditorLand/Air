//! # LibraryAir::Resilience::CircuitBreaker::Transition::RecordFailure: record a failed call and update the last failure time; opens the circuit at `FailureThreshold` in `Closed`, or from `HalfOpen`

impl ResilienceCircuitBreaker {
	/// Record a failed call and update the last failure time; opens the circuit
	/// at `FailureThreshold` in `Closed`, or from `HalfOpen`.
	pub async fn RecordFailure(&self) {
		let State = self.GetState().await;

		*self.LastFailureTime.write().await = Some(self.Clock.Uptime());

		match State {
			CircuitState::Closed => {
				// Increment failure count
				let Count =
					self.FailureCount.fetch_add(1, Ordering::AcqRel) + 1;

				if Count >= self.Config.FailureThreshold {
					// Open the circuit
					let _ = self
						.TransitionState(
							CircuitState::Open,
							"Failure threshold reached",
						)
						.await;

					self.SuccessCount.store(0, Ordering::Release);
				}
			},

			CircuitState::HalfOpen => {
				// Return to open state
				let _ = self
					.TransitionState(
						CircuitState::Open,
						"Failure in half-open state",
					)
					.await;

				self.SuccessCount.store(0, Ordering::Release);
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

use Hosted::Time::Clock as _;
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

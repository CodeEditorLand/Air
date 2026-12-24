impl Struct {
	/// Record a failed call and update the last failure time; opens the circuit
	/// at `FailureThreshold` in `Closed`, or from `HalfOpen`.
	pub async fn RecordFailure(&self) {
		let State = self.GetState().await;

		*self.LastFailureTime.write().await = Some(Instant::now());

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
use tokio::sync::{RwLock, broadcast};
use crate::dev_log;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitEvent::Struct as CircuitEvent;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::CircuitBreaker::Struct;

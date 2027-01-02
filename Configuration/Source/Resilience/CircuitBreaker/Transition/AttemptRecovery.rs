//! # LibraryAir::Resilience::CircuitBreaker::Transition::AttemptRecovery: return `true` when the circuit is `HalfOpen`, or when `Open` and `TimeoutSecs` have elapsed since the last failure (transitioning to `HalfOpen`)

impl ResilienceCircuitBreaker {
	/// Return `true` when the circuit is `HalfOpen`, or when `Open` and
	/// `TimeoutSecs` have elapsed since the last failure (transitioning to
	/// `HalfOpen`).
	pub async fn AttemptRecovery(&self) -> bool {
		let state = self.GetState().await;

		if state != CircuitState::Open {
			return state == CircuitState::HalfOpen;
		}

		match *self.LastFailureTime.read().await {
			Some(last_failure) => {
				if self.Clock.Uptime().saturating_sub(last_failure)
					>= Duration::from_secs(self.Config.TimeoutSecs)
				{
					let _ = self
						.TransitionState(
							CircuitState::HalfOpen,
							"Recovery timeout elapsed",
						)
						.await;

					self.SuccessCount.store(0, Ordering::Release);

					return true;
				}
			},

			None => {},
		}

		false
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

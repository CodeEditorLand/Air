impl Struct {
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
				if last_failure.elapsed()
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
use tokio::sync::{RwLock, broadcast};
use crate::dev_log;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitEvent::Struct as CircuitEvent;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::CircuitBreaker::Struct;

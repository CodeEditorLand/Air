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
		CircuitBreaker::Struct,
		CircuitBreakerConfig::Struct as CircuitBreakerConfig,
		CircuitEvent::Struct as CircuitEvent,
		CircuitState::Enum as CircuitState,
		CircuitStatistics::Struct as CircuitStatistics,
	},
	dev_log,
};

impl Struct {

	/// Return a snapshot of state and counters.
	pub async fn GetStatistics(&self) -> CircuitStatistics {
		CircuitStatistics {
			Failures:self.FailureCount.load(Ordering::Acquire),

			LastFailureTime:*self.LastFailureTime.read().await,

			Name:self.Name.clone(),

			State:self.GetState().await,

			StateTransitions:self
				.StateTransitionCounter
				.load(Ordering::Acquire),

			Successes:self.SuccessCount.load(Ordering::Acquire),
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
		CircuitBreaker::Struct,
		CircuitBreakerConfig::Struct as CircuitBreakerConfig,
		CircuitEvent::Struct as CircuitEvent,
		CircuitState::Enum as CircuitState,
		CircuitStatistics::Struct as CircuitStatistics,
	},
	dev_log,
};

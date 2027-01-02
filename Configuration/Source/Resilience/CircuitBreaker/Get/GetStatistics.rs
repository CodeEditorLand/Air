//! # LibraryAir::Resilience::CircuitBreaker::Get::GetStatistics: return a snapshot of state and counters

impl ResilienceCircuitBreaker {
	/// Return a snapshot of state and counters.
	pub async fn GetStatistics(&self) -> CircuitStatistics {
		CircuitStatistics {
			Failures: self.FailureCount.load(Ordering::Acquire),

			LastFailureTime: *self.LastFailureTime.read().await,

			Name: self.Name.clone(),

			State: self.GetState().await,

			StateTransitions: self
				.StateTransitionCounter
				.load(Ordering::Acquire),

			Successes: self.SuccessCount.load(Ordering::Acquire),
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

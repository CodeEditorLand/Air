//! # LibraryAir::Resilience::CircuitBreaker::Get::ImplClone: clone shares the state, counters, sender and config with the original

impl Clone for ResilienceCircuitBreaker {
	/// Clone shares the state, counters, sender and config with the original.
	fn clone(&self) -> Self {
		Self {
			Config: self.Config.clone(),

			Clock: self.Clock.clone(),

			EventTx: self.EventTx.clone(),

			FailureCount: self.FailureCount.clone(),

			LastFailureTime: self.LastFailureTime.clone(),

			Name: self.Name.clone(),

			State: self.State.clone(),

			StateTransitionCounter: self.StateTransitionCounter.clone(),

			SuccessCount: self.SuccessCount.clone(),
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

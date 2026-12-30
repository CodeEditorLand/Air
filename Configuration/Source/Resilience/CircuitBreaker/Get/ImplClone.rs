impl Clone for Struct {

	/// Clone shares the state, counters, sender and config with the original.
	fn clone(&self) -> Self {
		Self {
			Config:self.Config.clone(),

			Clock:self.Clock.clone(),

			EventTx:self.EventTx.clone(),

			FailureCount:self.FailureCount.clone(),

			LastFailureTime:self.LastFailureTime.clone(),

			Name:self.Name.clone(),

			State:self.State.clone(),

			StateTransitionCounter:self.StateTransitionCounter.clone(),

			SuccessCount:self.SuccessCount.clone(),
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

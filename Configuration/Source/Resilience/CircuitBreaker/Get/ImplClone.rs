impl Clone for Struct {
	/// Clone shares the state, counters, sender and config with the original.
	fn clone(&self) -> Self {
		Self {
			Config:self.Config.clone(),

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
use crate::dev_log;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitEvent::Struct as CircuitEvent;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::CircuitBreaker::Struct;

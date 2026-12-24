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

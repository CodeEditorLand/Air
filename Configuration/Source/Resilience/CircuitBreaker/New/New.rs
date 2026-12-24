impl Struct {
	/// Create a `Closed` breaker with `name`, `Config` and a broadcast channel
	/// of capacity 1000 for events.
	pub fn new(name:String, Config:CircuitBreakerConfig) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Config,

			EventTx:Arc::new(EventTx),

			FailureCount:Arc::new(AtomicU32::new(0)),

			LastFailureTime:Arc::new(RwLock::new(None)),

			Name:name.clone(),

			State:Arc::new(RwLock::new(CircuitState::Closed)),

			StateTransitionCounter:Arc::new(AtomicU32::new(0)),

			SuccessCount:Arc::new(AtomicU32::new(0)),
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

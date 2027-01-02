//! # LibraryAir::Resilience::CircuitBreaker::New::New: create a `Closed` breaker with `name`, `Config` and a broadcast channel of capacity 1000 for events

impl ResilienceCircuitBreaker {
	/// Create a `Closed` breaker with `name`, `Config` and a broadcast channel
	/// of capacity 1000 for events.
	pub fn new(name: String, Config: CircuitBreakerConfig) -> Self {
		Self::With_Clock(
			name,
			Config,
			Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create a `Closed` breaker over an injected monotonic clock.
	pub fn With_Clock(
		name: String,

		Config: CircuitBreakerConfig,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Config,

			Clock,

			EventTx: Arc::new(EventTx),

			FailureCount: Arc::new(AtomicU32::new(0)),

			LastFailureTime: Arc::new(RwLock::new(None)),

			Name: name.clone(),

			State: Arc::new(RwLock::new(CircuitState::Closed)),

			StateTransitionCounter: Arc::new(AtomicU32::new(0)),

			SuccessCount: Arc::new(AtomicU32::new(0)),
		}
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::Duration,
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

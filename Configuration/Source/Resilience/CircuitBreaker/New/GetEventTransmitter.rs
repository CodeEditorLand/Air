//! # LibraryAir::Resilience::CircuitBreaker::New::GetEventTransmitter: return a clone of the event sender for subscribing to `CircuitEvent`s

impl ResilienceCircuitBreaker {
	/// Return a clone of the event sender for subscribing to `CircuitEvent`s.
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<CircuitEvent> {
		(*self.EventTx).clone()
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

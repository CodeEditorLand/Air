//! # LibraryAir::Resilience::CircuitBreaker::New::GetState: return the current state

impl ResilienceCircuitBreaker {
	/// Return the current state.
	pub async fn GetState(&self) -> CircuitState { *self.State.read().await }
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

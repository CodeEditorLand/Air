impl Struct {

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
		CircuitBreaker::Struct,
		CircuitBreakerConfig::Struct as CircuitBreakerConfig,
		CircuitEvent::Struct as CircuitEvent,
		CircuitState::Enum as CircuitState,
		CircuitStatistics::Struct as CircuitStatistics,
	},
	dev_log,
};

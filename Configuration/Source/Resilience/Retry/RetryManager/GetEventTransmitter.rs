//! # LibraryAir::Resilience::Retry::RetryManager::GetEventTransmitter: return a clone of the event sender for subscribing to `RetryEvent`s

impl RetryRetryManager {
	/// Return a clone of the event sender for subscribing to `RetryEvent`s.
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<RetryEvent> {
		(*self.EventTx).clone()
	}
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		RetryEvent::RetryRetryEvent as RetryEvent,
		RetryManager::RetryRetryManager,
	},
	dev_log,
};

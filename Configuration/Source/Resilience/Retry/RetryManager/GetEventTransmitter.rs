impl Struct {
	/// Return a clone of the event sender for subscribing to `RetryEvent`s.
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<RetryEvent> {
		(*self.EventTx).clone()
	}
}

use std::{sync::Arc, time::{Duration, Instant}};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		RetryEvent::Struct as RetryEvent,
		RetryManager::Struct,
	},
	dev_log,
};

impl Struct {

	/// Return a clone of the event sender for subscribing to `RetryEvent`s.
	pub fn GetEventTransmitter(&self) -> broadcast::Sender<RetryEvent> {
		(*self.EventTx).clone()
	}
}

use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		RetryEvent::Struct as RetryEvent,
		RetryManager::Struct,
	},
	dev_log,
};

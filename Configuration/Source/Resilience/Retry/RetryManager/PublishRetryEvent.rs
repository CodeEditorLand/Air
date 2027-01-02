//! # LibraryAir::Resilience::Retry::RetryManager::PublishRetryEvent: send `event` on the broadcast channel, ignoring the absence of subscribers

impl RetryRetryManager {
	/// Send `event` on the broadcast channel, ignoring the absence of
	/// subscribers.
	pub fn PublishRetryEvent(&self, event: RetryEvent) {
		let _ = self.EventTx.send(event);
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

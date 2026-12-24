use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use crate::dev_log;
use crate::Resilience::Retry::RetryEvent::Struct as RetryEvent;
use crate::Resilience::Retry::RetryManager::Struct;

impl Struct {
	/// Send `event` on the broadcast channel, ignoring the absence of
	/// subscribers.
	pub fn PublishRetryEvent(&self, event:RetryEvent) {
		let _ = self.EventTx.send(event);
	}
}

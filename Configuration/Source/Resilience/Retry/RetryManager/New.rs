impl Struct {
	/// Create a manager for `Policy` with an empty budget map and an event
	/// channel of capacity 1000.
	pub fn new(Policy:RetryPolicy) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Budgets:Arc::new(BBTreeMap::new()),

			EventTx:Arc::new(EventTx),

			Policy,
		}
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
use crate::dev_log;
use crate::Resilience::Retry::RetryPolicy::Struct as RetryPolicy;
use crate::Resilience::Retry::RetryManager::Struct;

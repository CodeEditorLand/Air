//! # LibraryAir::Resilience::Retry::RetryManager::New: create a manager for `Policy` with an empty budget map and an event channel of capacity 1000

impl RetryRetryManager {
	/// Create a manager for `Policy` with an empty budget map and an event
	/// channel of capacity 1000.
	pub fn new(Policy: RetryPolicy) -> Self {
		Self::With_Clock(Policy, Arc::new(Hosted::Time::System_Clock::New()))
	}

	/// Create a manager over an injected monotonic clock.
	pub fn With_Clock(
		Policy: RetryPolicy,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		let (EventTx, _) = broadcast::channel(1000);

		Self {
			Budgets: Arc::new(BBTreeMap::new()),

			Clock,

			EventTx: Arc::new(EventTx),

			Policy,
		}
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		RetryManager::RetryRetryManager,
		RetryPolicy::RetryRetryPolicy as RetryPolicy,
	},
	dev_log,
};

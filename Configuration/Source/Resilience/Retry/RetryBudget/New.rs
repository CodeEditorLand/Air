impl Struct {
	/// Create an empty budget allowing `MaxPerMinute` attempts per minute.
	pub fn new(MaxPerMinute:u32) -> Self {
		Self::With_Clock(
			MaxPerMinute,
			Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create an empty budget over an injected monotonic clock.
	pub fn With_Clock(
		MaxPerMinute:u32,
		Clock:Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		Self { Attempts:Vec::new(), Clock, MaxPerMinute }
	}
}

use std::{
	collections::HashMap,
	sync::Arc,
	time::Duration,
};

use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{Resilience::Retry::RetryBudget::Struct, dev_log};

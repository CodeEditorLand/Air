//! # LibraryAir::Resilience::Retry::RetryBudget::New: create an empty budget allowing `MaxPerMinute` attempts per minute

impl RetryRetryBudget {
	/// Create an empty budget allowing `MaxPerMinute` attempts per minute.
	pub fn new(MaxPerMinute: u32) -> Self {
		Self::With_Clock(
			MaxPerMinute,
			Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create an empty budget over an injected monotonic clock.
	pub fn With_Clock(
		MaxPerMinute: u32,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		Self { Attempts: Vec::new(), Clock, MaxPerMinute }
	}
}

use std::{sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{Resilience::Retry::RetryBudget::RetryRetryBudget, dev_log};

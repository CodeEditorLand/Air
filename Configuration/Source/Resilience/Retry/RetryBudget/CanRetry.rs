//! # LibraryAir::Resilience::Retry::RetryBudget::CanRetry: drop attempts older than 60 s; record now and return `true` when under the cap, otherwise return `false`

impl RetryRetryBudget {
	/// Drop attempts older than 60 s; record now and return `true` when under
	/// the cap, otherwise return `false`.
	pub fn CanRetry(&mut self) -> bool {
		let Now = self.Clock.Uptime();

		self.Attempts.retain(|&attempt| {
			attempt.saturating_add(Duration::from_secs(60)) > Now
		});

		if self.Attempts.len() < self.MaxPerMinute as usize {
			self.Attempts.push(Now);

			true
		} else {
			false
		}
	}
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Clock as _;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{Resilience::Retry::RetryBudget::RetryRetryBudget, dev_log};

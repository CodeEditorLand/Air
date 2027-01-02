//! # LibraryAir::Resilience::Retry::RetryManager::CalculateRetryDelay: exponential backoff with jitter: `base * multiplier^(attempt-1)` capped at `MaxIntervalMs`, plus up to `base * JitterFactor` of random jitter; attempt 0 returns zero

impl RetryRetryManager {
	/// Exponential backoff with jitter: `base * multiplier^(attempt-1)` capped
	/// at `MaxIntervalMs`, plus up to `base * JitterFactor` of random jitter;
	/// attempt 0 returns zero.
	pub fn CalculateRetryDelay(&self, Attempt: u32) -> Duration {
		if Attempt == 0 {
			return Duration::from_millis(0);
		}

		let BaseDelay = (self.Policy.InitialIntervalMs as f64
			* self.Policy.BackoffMultiplier.powi(Attempt as i32 - 1))
		.min(self.Policy.MaxIntervalMs as f64) as u64;

		Duration::from_millis(
			BaseDelay
				+ ((rand::random::<f64>()
					* ((BaseDelay as f64 * self.Policy.JitterFactor) as u64)
						as f64) as u64),
		)
	}
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{Resilience::Retry::RetryManager::RetryRetryManager, dev_log};

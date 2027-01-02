//! # LibraryAir::Resilience::Retry::RetryManager::ValidatePolicy: validate the policy fields

impl RetryRetryManager {
	/// Validate the policy fields.
	///
	/// # Errors
	///
	/// Returns a message for the first invalid field: zero retries, zero or
	/// inverted intervals, a multiplier at or below 1.0, a jitter outside
	/// 0..=1 or a zero budget.
	pub fn ValidatePolicy(&self) -> Result<(), String> {
		if self.Policy.MaxRetries == 0 {
			return Err("MaxRetries must be greater than 0".to_string());
		}

		if self.Policy.InitialIntervalMs == 0 {
			return Err("InitialIntervalMs must be greater than 0".to_string());
		}

		if self.Policy.InitialIntervalMs > self.Policy.MaxIntervalMs {
			return Err("InitialIntervalMs cannot be greater than \
			            MaxIntervalMs"
				.to_string());
		}

		if self.Policy.BackoffMultiplier <= 1.0 {
			return Err(
				"BackoffMultiplier must be greater than 1.0".to_string()
			);
		}

		if self.Policy.JitterFactor < 0.0 || self.Policy.JitterFactor > 1.0 {
			return Err("JitterFactor must be between 0 and 1".to_string());
		}

		if self.Policy.BudgetPerMinute == 0 {
			return Err("BudgetPerMinute must be greater than 0".to_string());
		}

		Ok(())
	}
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{Resilience::Retry::RetryManager::RetryRetryManager, dev_log};

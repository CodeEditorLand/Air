//! # LibraryAir::Resilience::Retry::RetryManager::CalculateAdaptiveRetryDelay: look up `ErrorType` in `ErrorClassification` and return the class delay: linear for `RateLimited`, exponential for `ServerError`, retry delay for `Transient`, 100 ms otherwise

impl RetryRetryManager {
	/// Look up `ErrorType` in `ErrorClassification` and return the delay for
	/// that class: `(attempt + 1) * 5 s` for `RateLimited`,
	/// `InitialIntervalMs * 2^attempt` capped at `MaxIntervalMs` for
	/// `ServerError`, `CalculateRetryDelay` for `Transient`, and 100 ms for
	/// `NonRetryable` or `Unknown`.
	pub fn CalculateAdaptiveRetryDelay(
		&self,

		ErrorType: &str,

		attempt: u32,
	) -> Duration {
		let Class = self
			.Policy
			.ErrorClassification
			.get(ErrorType)
			.copied()
			.unwrap_or(ErrorClass::Unknown);

		match Class {
			ErrorClass::RateLimited => {
				Duration::from_millis(((attempt + 1) * 5000) as u64)
			},

			ErrorClass::ServerError => {
				Duration::from_millis(Hosted::Backoff::Millis::Fn(
					attempt,
					self.Policy.InitialIntervalMs,
					self.Policy.MaxIntervalMs,
				))
			},

			ErrorClass::Transient => self.CalculateRetryDelay(attempt),

			ErrorClass::NonRetryable | ErrorClass::Unknown => {
				Duration::from_millis(100)
			},
		}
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
		ErrorClass::RetryErrorClass as ErrorClass,
		RetryManager::RetryRetryManager,
	},
	dev_log,
};

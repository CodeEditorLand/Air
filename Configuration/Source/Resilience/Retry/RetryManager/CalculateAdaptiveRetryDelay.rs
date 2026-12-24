use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use crate::dev_log;
use crate::Resilience::Retry::ErrorClass::Enum as ErrorClass;
use crate::Resilience::Retry::RetryManager::Struct;

impl Struct {
	/// Look up `ErrorType` in `ErrorClassification` and return the delay for
	/// that class: `(attempt + 1) * 5 s` for `RateLimited`,
	/// `InitialIntervalMs * 2^attempt` capped at `MaxIntervalMs` for
	/// `ServerError`, `CalculateRetryDelay` for `Transient`, and 100 ms for
	/// `NonRetryable` or `Unknown`.
	pub fn CalculateAdaptiveRetryDelay(
		&self,

		ErrorType:&str,

		attempt:u32,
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
				let BaseDelay =
					self.Policy.InitialIntervalMs * 2_u64.pow(attempt);

				Duration::from_millis(BaseDelay.min(self.Policy.MaxIntervalMs))
			},

			ErrorClass::Transient => self.CalculateRetryDelay(attempt),

			ErrorClass::NonRetryable | ErrorClass::Unknown => {
				Duration::from_millis(100)
			},
		}
	}
}

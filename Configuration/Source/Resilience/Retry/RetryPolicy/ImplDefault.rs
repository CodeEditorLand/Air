//! # LibraryAir::Resilience::Retry::RetryPolicy::ImplDefault: return the default policy: 3 retries, 1000-32000 ms, multiplier 2.0, 0.1 jitter, 100 attempts/min and the built-in classifications

impl Default for RetryRetryPolicy {
	/// Return the default policy: 3 retries, 1000-32000 ms, multiplier 2.0,
	/// 0.1 jitter, 100 attempts/min and the built-in classifications.
	fn default() -> Self {
		let mut ErrorClassification = BBTreeMap::new();

		ErrorClassification
			.insert("timeout".to_string(), ErrorClass::Transient);

		ErrorClassification
			.insert("connection_refused".to_string(), ErrorClass::Transient);

		ErrorClassification
			.insert("connection_reset".to_string(), ErrorClass::Transient);

		ErrorClassification
			.insert("rate_limit_exceeded".to_string(), ErrorClass::RateLimited);

		ErrorClassification.insert(
			"authentication_failed".to_string(),
			ErrorClass::NonRetryable,
		);

		ErrorClassification
			.insert("unauthorized".to_string(), ErrorClass::NonRetryable);

		ErrorClassification
			.insert("not_found".to_string(), ErrorClass::NonRetryable);

		ErrorClassification
			.insert("server_error".to_string(), ErrorClass::ServerError);

		ErrorClassification.insert(
			"internal_server_error".to_string(),
			ErrorClass::ServerError,
		);

		ErrorClassification
			.insert("service_unavailable".to_string(), ErrorClass::ServerError);

		ErrorClassification
			.insert("gateway_timeout".to_string(), ErrorClass::Transient);

		Self {
			BackoffMultiplier: 2.0,

			BudgetPerMinute: 100,

			ErrorClassification,

			InitialIntervalMs: 1000,

			JitterFactor: 0.1,

			MaxIntervalMs: 32000,

			MaxRetries: 3,
		}
	}
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		ErrorClass::RetryErrorClass as ErrorClass,
		RetryPolicy::{RetryRetryPolicy as RetryPolicy, RetryRetryPolicy},
	},
	dev_log,
};

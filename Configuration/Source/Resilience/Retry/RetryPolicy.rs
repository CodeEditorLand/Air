//! # LibraryAir::Resilience::Retry::RetryPolicy: retry policy configuration - controls all delay and budget parameters

#[path = "RetryPolicy/ImplDefault.rs"]
pub mod ImplDefault;

/// Retry policy configuration - controls all delay and budget parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryRetryPolicy {
	/// Maximum retries after the first attempt; default 3.
	pub MaxRetries: u32,

	/// Initial backoff interval in milliseconds; default 1000.
	pub InitialIntervalMs: u64,

	/// Upper bound on the backoff base in milliseconds; default 32000.
	pub MaxIntervalMs: u64,

	/// Multiplier applied per attempt; default 2.0.
	pub BackoffMultiplier: f64,

	/// Jitter fraction 0-1 of the base delay added randomly; default 0.1.
	pub JitterFactor: f64,

	/// Maximum attempts per minute per service; default 100.
	pub BudgetPerMinute: u32,

	/// Map from message pattern to error class.
	pub ErrorClassification: BBTreeMap<String, ErrorClass>,
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::ErrorClass::RetryErrorClass as ErrorClass,
	dev_log,
};

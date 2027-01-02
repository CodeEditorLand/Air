//! # LibraryAir::Resilience::Retry::ErrorClass: error classification for adaptive retry policies

/// Error classification for adaptive retry policies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryErrorClass {
	/// Transient: network timeouts, temporary failures.
	Transient,

	/// Non-retryable: authentication errors, invalid requests.
	NonRetryable,

	/// Rate-limited: 429 Too Many Requests.
	RateLimited,

	/// Server errors: 500-599.
	ServerError,

	/// Unrecognised error pattern.
	Unknown,
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::dev_log;

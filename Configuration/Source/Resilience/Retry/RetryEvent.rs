//! # LibraryAir::Resilience::Retry::RetryEvent: telemetry event published after every retry attempt

/// Telemetry event published after every retry attempt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryRetryEvent {
	/// Service name the attempt belongs to.
	pub Service: String,

	/// Zero-based attempt number.
	pub Attempt: u32,

	/// Classification of the error, if any.
	pub ErrorClass: ErrorClass,

	/// Delay before the next retry in milliseconds.
	pub DelayMs: u64,

	/// Whether the attempt succeeded.
	pub Success: bool,

	/// Redacted error message, if any.
	pub ErrorMessage: Option<String>,
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::ErrorClass::RetryErrorClass as ErrorClass,
	dev_log,
};

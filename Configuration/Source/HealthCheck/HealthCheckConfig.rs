//! # HealthCheck::HealthCheckConfig: the thresholds a check runs under
//!
//! ## Contract
//!
//! - `HealthCheckConfig`: explicit thresholds: `DefaultCheckInterval`,
//!   `HistoryRetention`, `ConsecutiveFailuresThreshold`,
//!   `ResponseTimeThresholdMs`, `EnableAutoRecovery`, `RecoveryTimeoutSec`.
//! - `Default`: 30 s interval, 100 records, 3 failures, 5000 ms response
//!   threshold, auto recovery on, 60 s recovery timeout.
//!
//! ## Limits
//!
//! - A plain record: it validates no range and enforces nothing;
//!   `HealthCheckManager` reads the fields directly.

use serde::{Deserialize, Serialize};

/// Health check configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckConfig {

	/// Default check interval in seconds.
	pub DefaultCheckInterval:u64,

	/// Health history retention, in number of records.
	pub HistoryRetention:usize,

	/// Consecutive failures that trigger recovery.
	pub ConsecutiveFailuresThreshold:u32,

	/// Response time threshold in milliseconds.
	pub ResponseTimeThresholdMs:u64,

	/// Whether automatic recovery is enabled.
	pub EnableAutoRecovery:bool,

	/// Recovery timeout in seconds.
	pub RecoveryTimeoutSec:u64,
}

impl Default for HealthCheckConfig {

	fn default() -> Self {
		Self {
			ConsecutiveFailuresThreshold:3,

			DefaultCheckInterval:30,

			EnableAutoRecovery:true,

			HistoryRetention:100,

			RecoveryTimeoutSec:60,

			ResponseTimeThresholdMs:5000,
		}
	}
}

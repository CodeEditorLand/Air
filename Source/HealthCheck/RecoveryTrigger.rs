//! # HealthCheck::RecoveryTrigger: why recovery was attempted
//!
//! ## What this is
//!
//! The three conditions that justify a recovery attempt: a run of consecutive
//! failures, a response time over threshold, or a service that stopped
//! responding.
//!
//! ## What it refuses
//!
//! - An unquantified trigger: the first two variants carry their number, so a
//!   recovery can be explained after the fact rather than asserted.

use serde::{Deserialize, Serialize};

/// Recovery trigger conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecoveryTrigger {
	/// Trigger after N consecutive failures
	ConsecutiveFailures(u32),

	/// Trigger when response time exceeds threshold
	ResponseTimeExceeds(u64),

	/// Trigger when service becomes unresponsive
	ServiceUnresponsive,
}

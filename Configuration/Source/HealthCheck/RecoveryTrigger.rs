//! # HealthCheck::RecoveryTrigger: why recovery was attempted
//!
//! ## Contract
//!
//! - `Enum { ConsecutiveFailures(u32), ResponseTimeExceeds(u64),
//!   ServiceUnresponsive }`: the three trigger conditions; the first two carry
//!   their threshold.
//!
//! ## Limits
//!
//! - `HealthCheckManager` does not read this enum; it compares `FailureCount`
//!   and `ResponseTimeMs` against `HealthCheckConfig` thresholds directly.
//! - No unit is attached to the `ResponseTimeExceeds` value; the manager's
//!   comparison is in milliseconds.

use serde::{Deserialize, Serialize};

/// Recovery trigger conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Enum {
	/// Trigger after N consecutive failures.
	ConsecutiveFailures(u32),

	/// Trigger when response time exceeds threshold.
	ResponseTimeExceeds(u64),

	/// Trigger when service becomes unresponsive.
	ServiceUnresponsive,
}

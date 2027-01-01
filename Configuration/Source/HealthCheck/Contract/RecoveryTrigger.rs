//! # HealthCheck::Contract::RecoveryTrigger: why recovery was attempted
//!
//! ## Contract
//!
//! - `Enum { ConsecutiveFailures(u32), ResponseTimeExceeds(u64),
//!   ServiceUnresponsive }`: the three trigger conditions; the first two carry
//!   their threshold.
//!
//! ## Limits
//!
//! - `HealthCheckManager` reads `ResponseTimeExceeds(limit)` for registered
//!   recovery actions in `HandleResponseTimeRecovery`; `ConsecutiveFailures`
//!   and `ServiceUnresponsive` are not consulted (the manager compares
//!   `FailureCount` and `ResponseTimeMs` against `HealthCheckConfig` thresholds
//!   directly).
//! - No unit is attached to the `ResponseTimeExceeds` value; the manager's
//!   comparison is in milliseconds.

/// Recovery trigger conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContractRecoveryTrigger {

	/// Trigger after N consecutive failures.
	ConsecutiveFailures(u32),

	/// Trigger when response time exceeds threshold.
	ResponseTimeExceeds(u64),

	/// Trigger when service becomes unresponsive.
	ServiceUnresponsive,
}

use serde::{Deserialize, Serialize};

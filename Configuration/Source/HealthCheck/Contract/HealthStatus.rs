//! # HealthCheck::Contract::HealthStatus: the verdict on one service
//!
//! ## Contract
//!
//! - `Enum { Healthy, Degraded, Unhealthy, Unknown }`: the four verdicts.
//! - `MUST NOT` report an unchecked service as healthy: `Unknown` is its own
//!   variant (mechanism: enum type).
//!
//! ## Limits
//!
//! - Carries no detection logic; `HealthCheckManager` sets the verdict.

/// Health status of one service.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContractHealthStatus {
	/// Service is healthy.
	Healthy,

	/// Service is degraded but functional.
	Degraded,

	/// Service is unhealthy.
	Unhealthy,

	/// Service is unknown or has not been checked.
	Unknown,
}

use serde::{Deserialize, Serialize};

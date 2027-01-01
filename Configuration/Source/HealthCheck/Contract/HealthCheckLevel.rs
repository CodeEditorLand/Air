//! # HealthCheck::Contract::HealthCheckLevel: how deep a check goes
//!
//! ## Contract
//!
//! - `Enum { Alive, Responsive, Functional }`: the three check depths.
//! - `MUST NOT` imply a deeper depth than was proven: a passing `Alive` check
//!   is not `Responsive` or `Functional` (mechanism: separate variants).
//!
//! ## Limits
//!
//! - Carries no probe logic; `HealthCheckManager::RegisterService` stores the
//!   level and `CheckService` does not branch on it.

/// Health check level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContractHealthCheckLevel {

	/// Basic liveness check.
	Alive,

	/// Service responds to requests.
	Responsive,

	/// Service performs its core function.
	Functional,
}

use serde::{Deserialize, Serialize};

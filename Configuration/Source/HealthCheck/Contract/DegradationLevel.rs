//! # HealthCheck::Contract::DegradationLevel: how far a service has fallen
//!
//! ## Contract
//!
//! - `Enum { Optimal, Acceptable, Degraded, Critical }`: four levels in
//!   increasing severity describing a service's distance from healthy.
//!
//! ## Limits
//!
//! - The enum derives no ordering trait; callers compare variants by `match`,
//!   and the severity order is only the declaration order.
//! - Carries no threshold logic; `PerformanceIndicators` stores the level.

/// How far a service has fallen from optimal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContractDegradationLevel {

	/// Operating at full health.
	Optimal,

	/// Minor deviation, still within tolerance.
	Acceptable,

	/// Noticeably impaired but serving.
	Degraded,

	/// Severe impairment requiring action.
	Critical,
}

use serde::{Deserialize, Serialize};

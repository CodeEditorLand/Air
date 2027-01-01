//! # HealthCheck::Contract::WarningSeverity: how serious a warning is
//!
//! ## Contract
//!
//! - `Enum { Low, Medium, High, Critical }`: the four severity levels of one
//!   health warning.
//! - `MUST NOT` merge severities into a single warning bucket: each level is a
//!   distinct variant (mechanism: enum type).
//!
//! ## Limits
//!
//! - Orders severity only; it carries no threshold and nothing here decides
//!   which level a warning receives.

/// Severity level of one health warning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContractWarningSeverity {

	/// Minor pressure that needs no immediate action.
	Low,

	/// Pressure worth watching.
	Medium,

	/// Pressure that needs attention.
	High,

	/// Pressure that needs immediate action.
	Critical,
}

use serde::{Deserialize, Serialize};

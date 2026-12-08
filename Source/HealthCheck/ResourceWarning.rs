//! # HealthCheck::ResourceWarning: one resource over its limit
//!
//! ## What this is
//!
//! A warning about a resource - what kind it is, how severe, and the
//! measurement that tripped it.
//!
//! ## What it refuses
//!
//! - An unqualified warning: the type and severity travel together, so a `High`
//!   warning is always high *for something* rather than a bare adjective.

use serde::{Deserialize, Serialize};

use super::{
	ResourceWarningType::ResourceWarningType,
	WarningSeverity::WarningSeverity,
};

/// Resource warning types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceWarning {
	pub WarningType:ResourceWarningType,

	pub ServiceName:Option<String>,

	pub CurrentValue:f64,

	pub Threshold:f64,

	pub Severity:WarningSeverity,

	pub Timestamp:u64,
}

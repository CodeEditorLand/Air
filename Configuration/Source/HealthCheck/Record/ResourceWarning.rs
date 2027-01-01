//! # HealthCheck::Record::ResourceWarning: one resource over its limit
//!
//! ## Contract
//!
//! - `Struct { WarningType, ServiceName, CurrentValue, Threshold, Severity,
//!   Timestamp }`: one resource measurement over its threshold, with its type
//!   and severity.
//!
//! ## Limits
//!
//! - A plain record: no comparison of `CurrentValue` against `Threshold` and
//!   nothing in Air constructs one; `HealthCheckResponse` carries the list.

/// One resource measurement over its threshold.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordResourceWarning {
	/// Kind of resource measured.
	pub WarningType: ResourceWarningType,

	/// Service the measurement belongs to, when it belongs to one.
	pub ServiceName: Option<String>,

	/// Measured value.
	pub CurrentValue: f64,

	/// Limit the value crossed.
	pub Threshold: f64,

	/// Severity of the warning.
	pub Severity: WarningSeverity,

	/// Time of the measurement in milliseconds since the UNIX epoch.
	pub Timestamp: u64,
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::{
	ResourceWarningType::ContractResourceWarningType as ResourceWarningType,
	WarningSeverity::ContractWarningSeverity as WarningSeverity,
};

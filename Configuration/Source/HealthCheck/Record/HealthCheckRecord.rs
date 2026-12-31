//! # HealthCheck::Record::HealthCheckRecord: one check's outcome
//!
//! ## Contract
//!
//! - `Struct { Timestamp, ServiceName, Status, ResponseTimeMs, ErrorMessage }`:
//!   one entry in the health history.
//! - `MUST` carry a timestamp (`Timestamp` is a required field).
//! - `MUST NOT` report an unmeasured time as zero: `ResponseTimeMs` is optional
//!   (mechanism: `Option<u64>`).
//!
//! ## Limits
//!
//! - A plain record; `HealthCheckManager::RecordHealthCheck` creates it and
//!   trims the list.

/// Health check record for history tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordHealthCheckRecord {
	/// Check time in milliseconds since the UNIX epoch.
	pub Timestamp:u64,

	/// Service name.
	pub ServiceName:String,

	/// Health status.
	pub Status:HealthStatus,

	/// Response time in milliseconds, when measured.
	pub ResponseTimeMs:Option<u64>,

	/// Error message, if any.
	pub ErrorMessage:Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::HealthStatus::ContractHealthStatus as HealthStatus;

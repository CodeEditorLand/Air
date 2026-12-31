//! # HealthCheck::Record::ServiceHealth: one service's recorded health
//!
//! ## Contract
//!
//! - `Struct { ServiceName, Status, LastCheck, LastSuccess, FailureCount,
//!   ErrorMessage, ResponseTimeMs, CheckLevel }`: one service's verdict
//!   together with the check timestamps, failure count and last error.
//!
//! ## Limits
//!
//! - A plain record: it carries no check logic and does not verify that
//!   `LastCheck` or `LastSuccess` is recent; `HealthCheckManager` populates and
//!   updates it.

/// One service's recorded health and the evidence of its last check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordServiceHealthRow {
	/// Service name.
	pub ServiceName:String,

	/// Current health status.
	pub Status:HealthStatus,

	/// Time of the last check in milliseconds since the UNIX epoch.
	pub LastCheck:u64,

	/// Time of the last successful check in milliseconds since the UNIX
	/// epoch, when one has succeeded.
	pub LastSuccess:Option<u64>,

	/// Consecutive failed checks.
	pub FailureCount:u32,

	/// Message from the last failed check, when one failed.
	pub ErrorMessage:Option<String>,

	/// Last measured response time in milliseconds, when measured.
	pub ResponseTimeMs:Option<u64>,

	/// Depth of the check that produced the status.
	pub CheckLevel:HealthCheckLevel,
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::{
	HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
	HealthStatus::ContractHealthStatus as HealthStatus,
};

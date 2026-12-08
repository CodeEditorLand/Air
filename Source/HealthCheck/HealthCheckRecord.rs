//! # HealthCheck::HealthCheckRecord: one check's outcome
//!
//! ## What this is
//!
//! A single entry in the health history: when the check ran, which service it
//! covered, the status it produced, how long the response took, and the error if
//! there was one.
//!
//! ## What it refuses
//!
//! - A record with no time: `Timestamp` is required, so history cannot contain an
//!   entry that cannot be placed.
//! - A fake timing: `ResponseTimeMs` is optional, so a check that could not measure
//!   reports `None` rather than zero.

use serde::{Deserialize, Serialize};

use super::HealthStatus::HealthStatus;

/// Health check record for history tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckRecord {
	/// Timestamp
	pub Timestamp:u64,

	/// Service name
	pub ServiceName:String,

	/// Health status
	pub Status:HealthStatus,

	/// Response time in milliseconds
	pub ResponseTimeMs:Option<u64>,

	/// Error message (if any)
	pub ErrorMessage:Option<String>,
}

//! # HealthCheck::Struct: one service's health
//!
//! ## What this is
//!
//! A service's status, when it was last checked, when it last succeeded, and
//! how many failures it has accumulated.
//!
//! ## What it refuses
//!
//! - A status without evidence: `LastCheck` and `LastSuccess` travel with the
//!   verdict, so "healthy" can be traced to a check that actually ran.

use serde::{Deserialize, Serialize};

use super::{
	HealthCheckLevel::Enum as HealthCheckLevel,
	HealthStatus::Enum as HealthStatus,
};

/// Service health information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Service name
	pub ServiceName:String,

	/// Current health status
	pub Status:HealthStatus,

	/// Last check timestamp
	pub LastCheck:u64,

	/// Last successful check timestamp
	pub LastSuccess:Option<u64>,

	/// Failure count
	pub FailureCount:u32,

	/// Error message (if any)
	pub ErrorMessage:Option<String>,

	/// Response time in milliseconds
	pub ResponseTimeMs:Option<u64>,

	/// Health check level
	pub CheckLevel:HealthCheckLevel,
}

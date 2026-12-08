//! # HealthCheck::ResourceWarningType: which resource is under pressure
//!
//! ## What this is
//!
//! The kinds of pressure a check can report: high memory, high CPU, low disk,
//! and their siblings.
//!
//! ## What it refuses
//!
//! - A generic "resource problem": each pressure has its own variant, so a
//!   warning always names what is running out.

use serde::{Deserialize, Serialize};

/// Resource warning types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResourceWarningType {
	HighMemoryUsage,

	HighCPUUsage,

	LowDiskSpace,

	ConnectionPoolExhausted,

	ThreadPoolExhausted,

	HighLatency,

	HighErrorRate,

	DatabaseConnectivityIssue,
}

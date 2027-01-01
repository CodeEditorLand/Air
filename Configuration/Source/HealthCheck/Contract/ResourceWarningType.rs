//! # HealthCheck::Contract::ResourceWarningType: which resource is under pressure
//!
//! ## Contract
//!
//! - `Enum { HighMemoryUsage, HighCPUUsage, LowDiskSpace,
//!   ConnectionPoolExhausted, ThreadPoolExhausted, HighLatency, HighErrorRate,
//!   DatabaseConnectivityIssue }`: the kinds of pressure a check can report.
//! - `MUST NOT` collapse resource pressure into one generic variant: each
//!   pressure keeps its own variant (mechanism: enum type).
//!
//! ## Limits
//!
//! - Names the pressure only; it carries no measurement, threshold or severity,
//!   and nothing here detects pressure.

/// Kinds of resource pressure a health check can report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContractResourceWarningType {

	/// Memory usage is above its limit.
	HighMemoryUsage,

	/// CPU usage is above its limit.
	HighCPUUsage,

	/// Free disk space is below its limit.
	LowDiskSpace,

	/// The connection pool has no free connections.
	ConnectionPoolExhausted,

	/// The thread pool has no free threads.
	ThreadPoolExhausted,

	/// Request latency is above its limit.
	HighLatency,

	/// The error rate is above its limit.
	HighErrorRate,

	/// The database cannot be reached or is failing.
	DatabaseConnectivityIssue,
}

use serde::{Deserialize, Serialize};

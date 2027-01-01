//! # ApplicationState::PerformanceMetrics: request counts and timings
//!
//! ## Contract
//!
//! - `Struct { TotalRequest, SuccessfulRequest, FailedRequest,
//!   AverageResponseTime, UptimeSeconds, LastUpdated }`: request totals,
//!   average response time, process uptime and sample time.
//! - `MUST NOT` quote a success rate without its denominator: `TotalRequest`
//!   travels with the successful and failed counts (mechanism: type).
//!
//! ## Limits
//! - Classification: external wire/API snapshot payload (serde
//!   Serialize/Deserialize, projected into gRPC performance responses and CLI
//!   output) - boundary payload preserved verbatim, not a Container row.
//!
//! - Holds no validation or arithmetic: it does not check that successful plus
//!   failed equals total or that `AverageResponseTime` is derived.

/// Performance counters for the daemon.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationStatePerformanceMetrics {
	/// Total requests observed.
	pub TotalRequest: u64,

	/// Requests that completed successfully.
	pub SuccessfulRequest: u64,

	/// Requests that failed.
	pub FailedRequest: u64,

	/// Average response time maintained by the writer.
	pub AverageResponseTime: f64,

	/// Process uptime in seconds.
	pub UptimeSeconds: u64,

	/// Unix timestamp of the last update.
	pub LastUpdated: u64,
}

use serde::{Deserialize, Serialize};

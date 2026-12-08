//! # crate::CLI::ResponseTypes::ServiceMetrics: Per-service request latency counters.
//!
//! ## What this is
//!
//! Per-service request latency counters.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

/// Per-service request latency counters.
#[derive(Debug, Serialize, Deserialize)]
pub struct ServiceMetrics {
	pub name:String,

	pub requests_total:u64,

	pub requests_success:u64,

	pub requests_failed:u64,

	pub average_latency_ms:f64,

	pub p99_latency_ms:f64,
}

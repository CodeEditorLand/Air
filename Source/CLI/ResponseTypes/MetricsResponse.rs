//! # crate::CLI::ResponseTypes::MetricsResponse: Aggregated performance metrics snapshot.
//!
//! ## What this is
//!
//! Aggregated performance metrics snapshot.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::CLI::ResponseTypes::ServiceMetrics::ServiceMetrics;

/// Aggregated performance metrics snapshot.
#[derive(Debug, Serialize, Deserialize)]
pub struct MetricsResponse {
	pub timestamp:String,

	pub memory_used_mb:f64,

	pub memory_available_mb:f64,

	pub cpu_usage_percent:f64,

	pub disk_used_mb:u64,

	pub disk_available_mb:u64,

	pub active_connections:u32,

	pub processed_requests:u64,

	pub failed_requests:u64,

	pub service_metrics:HashMap<String, ServiceMetrics>,
}

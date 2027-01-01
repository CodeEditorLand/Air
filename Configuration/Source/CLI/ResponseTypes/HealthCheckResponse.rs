//! # LibraryAir::CLI::ResponseTypes::HealthCheckResponse: health-check sweep result
//!
//! ## Contract
//!
//! - `ResponseTypesHealthCheckResponse`: serializable result of a health-check
//!   sweep across all services, with overall status, percentage, per-service
//!   detail and timestamp.
//! - `MUST` serialize with the serde field names `overall_healthy`,
//!   `overall_health_percentage`, `services` and `timestamp`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns probing services and
//!   computing the percentage.

/// Result of a health-check sweep across all services.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesHealthCheckResponse {
	/// Whether every service passed its health check.
	pub overall_healthy: bool,

	/// Share of healthy services as a percentage.
	pub overall_health_percentage: f64,

	/// Per-service health detail keyed by service name.
	pub services: BBTreeMap<String, ServiceHealthDetail>,

	/// Timestamp string supplied by the daemon.
	pub timestamp: String,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::CLI::ResponseTypes::ServiceHealthDetail::ResponseTypesServiceHealthDetail as ServiceHealthDetail;

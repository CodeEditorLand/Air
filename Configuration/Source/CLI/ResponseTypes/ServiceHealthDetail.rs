//! # LibraryAir::CLI::ResponseTypes::ServiceHealthDetail: one service health detail
//!
//! ## Contract
//!
//! - `ResponseTypesServiceHealthDetail`: serializable fine-grained health
//!   detail for one service: name, healthy flag, response time, last check
//!   stamp and detail text.
//! - `MUST` serialize with the serde field names `name`, `healthy`,
//!   `response_time_ms`, `last_check` and `details`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns probing and populating
//!   the detail.

/// Fine-grained health detail for one service.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesServiceHealthDetail {
	/// Service name.
	pub name: String,

	/// Whether the service is healthy.
	pub healthy: bool,

	/// Probe response time in milliseconds.
	pub response_time_ms: u64,

	/// Last-check timestamp string supplied by the daemon.
	pub last_check: String,

	/// Free-form detail text.
	pub details: String,
}

use serde::{Deserialize, Serialize};

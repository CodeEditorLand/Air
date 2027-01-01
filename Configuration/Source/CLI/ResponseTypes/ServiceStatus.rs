//! # LibraryAir::CLI::ResponseTypes::ServiceStatus: per-service status entry
//!
//! ## Contract
//!
//! - `ResponseTypesServiceStatusRow`: serializable status of one service inside
//!   a `StatusResponse`: name, running flag, health, uptime and optional error.
//! - `MUST` serialize with the serde field names `name`, `running`, `health`,
//!   `uptime_secs` and `error`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns service status.

/// Per-service status inside a `StatusResponse`.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesServiceStatusRow {
	/// Service name.
	pub name: String,

	/// Whether the service is running.
	pub running: bool,

	/// Coarse health classification.
	pub health: ServiceHealth,

	/// Service uptime in seconds.
	pub uptime_secs: u64,

	/// Last error message, when present.
	pub error: Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::CLI::ResponseTypes::{
	ServiceHealth::ResponseTypesServiceHealth as ServiceHealth,
	StatusResponse::ResponseTypesStatusResponse as StatusResponse,
};

//! # LibraryAir::CLI::ResponseTypes::StatusResponse: overall daemon and service status
//!
//! ## Contract
//!
//! - `ResponseTypesStatusResponse`: serializable daemon status with running
//!   flag, uptime, version, per-service status map and timestamp.
//! - `MUST` serialize with the serde field names `daemon_running`,
//!   `uptime_secs`, `version`, `services` and `timestamp`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns status reporting.

/// Overall daemon and services status.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesStatusResponse {
	/// Whether the daemon process is running.
	pub daemon_running: bool,

	/// Daemon uptime in seconds.
	pub uptime_secs: u64,

	/// Daemon version string.
	pub version: String,

	/// Per-service status keyed by service name.
	pub services: BBTreeMap<String, ServiceStatus>,

	/// Timestamp string supplied by the daemon.
	pub timestamp: String,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::CLI::ResponseTypes::ServiceStatus::ResponseTypesServiceStatusRow as ServiceStatus;

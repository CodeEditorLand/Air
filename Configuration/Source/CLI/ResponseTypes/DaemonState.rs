//! # LibraryAir::CLI::ResponseTypes::DaemonState: full daemon state snapshot
//!
//! ## Contract
//!
//! - `ResponseTypesDaemonState`: serializable debug dump of the daemon:
//!   timestamp, version, uptime, service map, connections and plugin state.
//! - `MUST` serialize with the serde field names `timestamp`, `version`,
//!   `uptime_secs`, `services`, `connections` and `plugin_state`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; `services` and `plugin_state` are
//!   opaque JSON values and the daemon owns capturing them.

/// Full daemon state snapshot for debug dumps.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesDaemonState {
	/// UTC timestamp of the snapshot.
	pub timestamp: DateTime<Utc>,

	/// Daemon version string.
	pub version: String,

	/// Daemon uptime in seconds.
	pub uptime_secs: u64,

	/// Service states keyed by service name.
	pub services: BBTreeMap<String, serde_json::Value>,

	/// Active IPC connections.
	pub connections: Vec<ConnectionInfo>,

	/// Plugin state as opaque JSON.
	pub plugin_state: serde_json::Value,
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json;
use bbtree::unsync::BBTreeMap;

use crate::CLI::ResponseTypes::ConnectionInfo::ResponseTypesConnectionInfoRow as ConnectionInfo;

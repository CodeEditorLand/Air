//! # LibraryAir::CLI::ResponseTypes::ConnectionInfo: active IPC connection metadata
//!
//! ## Contract
//!
//! - `ResponseTypesConnectionInfoRow`: serializable metadata for one active IPC
//!   connection: id, remote address, connect time, optional service and active
//!   flag.
//! - `MUST` serialize with the serde field names `id`, `remote_address`,
//!   `connected_at`, `service` and `active`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns connection tracking.

/// One active IPC connection.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseTypesConnectionInfoRow {
	/// Connection identifier.
	pub id: String,

	/// Remote peer address.
	pub remote_address: String,

	/// UTC timestamp when the connection was established.
	pub connected_at: DateTime<Utc>,

	/// Service the connection belongs to, when known.
	pub service: Option<String>,

	/// Whether the connection is currently active.
	pub active: bool,
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

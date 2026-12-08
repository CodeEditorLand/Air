//! # crate::CLI::ResponseTypes::ConnectionInfo: Active IPC connection metadata.
//!
//! ## What this is
//!
//! Active IPC connection metadata.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Active IPC connection metadata.
#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectionInfo {
	pub id:String,

	pub remote_address:String,

	pub connected_at:DateTime<Utc>,

	pub service:Option<String>,

	pub active:bool,
}

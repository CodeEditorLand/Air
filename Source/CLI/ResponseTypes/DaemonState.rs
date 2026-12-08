//! # crate::CLI::ResponseTypes::DaemonState: Full daemon state snapshot (debug dump).
//!
//! ## What this is
//!
//! Full daemon state snapshot (debug dump).
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json;

use crate::CLI::ResponseTypes::ConnectionInfo::ConnectionInfo;

/// Full daemon state snapshot (debug dump).
#[derive(Debug, Serialize, Deserialize)]
pub struct DaemonState {
	pub timestamp:DateTime<Utc>,

	pub version:String,

	pub uptime_secs:u64,

	pub services:HashMap<String, serde_json::Value>,

	pub connections:Vec<ConnectionInfo>,

	pub plugin_state:serde_json::Value,
}

//! # crate::CLI::ResponseTypes::StatusResponse: Overall daemon + services status.
//!
//! ## What this is
//!
//! Overall daemon + services status.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::CLI::ResponseTypes::ServiceStatus::ServiceStatus;

/// Overall daemon + services status.
#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
	pub daemon_running:bool,

	pub uptime_secs:u64,

	pub version:String,

	pub services:HashMap<String, ServiceStatus>,

	pub timestamp:String,
}

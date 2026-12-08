//! # crate::CLI::ResponseTypes::Struct: Per-service status inside a `StatusResponse`.
//!
//! ## What this is
//!
//! Per-service status inside a `StatusResponse`.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

use crate::CLI::ResponseTypes::{
	ServiceHealth::Enum as ServiceHealth,
	StatusResponse::Struct as StatusResponse,
};

/// Per-service status inside a `StatusResponse`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub running:bool,

	pub health:ServiceHealth,

	pub uptime_secs:u64,

	pub error:Option<String>,
}

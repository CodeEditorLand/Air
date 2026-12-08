//! # crate::CLI::ResponseTypes::ServiceHealthDetail: Fine-grained health detail for one service.
//!
//! ## What this is
//!
//! Fine-grained health detail for one service.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

/// Fine-grained health detail for one service.
#[derive(Debug, Serialize, Deserialize)]
pub struct ServiceHealthDetail {
	pub name:String,

	pub healthy:bool,

	pub response_time_ms:u64,

	pub last_check:String,

	pub details:String,
}

//! # crate::CLI::ResponseTypes::ConfigResponse: Configuration key/value read result.
//!
//! ## What this is
//!
//! Configuration key/value read result.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};
use serde_json;

/// Configuration key/value read result.
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigResponse {
	pub key:Option<String>,

	pub value:serde_json::Value,

	pub path:String,

	pub modified:String,
}

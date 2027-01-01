//! # LibraryAir::CLI::ResponseTypes::ConfigResponse: configuration read result
//!
//! ## Contract
//!
//! - `ConfigurationResponse`: serializable read result for one configuration
//!   key with its JSON value, source file path and modified stamp.
//! - `MUST` serialize with the serde field names `key`, `value`, `path` and
//!   `modified`.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the daemon owns reading the value and
//!   the `modified` stamp is carried as an opaque string.

/// One configuration key/value read result.
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigurationResponse {
	/// Configuration key, when present.
	pub key: Option<String>,

	/// Configuration value as JSON.
	pub value: serde_json::Value,

	/// Configuration file path the value came from.
	pub path: String,

	/// Last-modified stamp as supplied by the daemon.
	pub modified: String,
}

use serde::{Deserialize, Serialize};
use serde_json;

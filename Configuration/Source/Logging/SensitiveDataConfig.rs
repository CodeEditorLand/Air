//! # LibraryAir::Logging::SensitiveDataConfig: log redaction settings
//!
//! ## Contract
//!
//! - `SensitiveDataConfig { Enabled, CustomPatterns, IncludeStandardPatterns
//!   }`: serializable redaction settings.
//! - `Default` sets `Enabled` and `IncludeStandardPatterns` to `true` and
//!   `CustomPatterns` to an empty list.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `SensitiveDataFilter` compiles
//!   the patterns and owns redaction.
//! - `CustomPatterns` are regex source strings; this type does not validate
//!   them.

use serde::{Deserialize, Serialize};

/// Sensitive data redaction settings passed to `SensitiveDataFilter::new`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensitiveDataConfig {

	/// Enable automatic sensitive data redaction.
	pub Enabled:bool,

	/// Custom regex patterns to redact; each is compiled by
	/// `SensitiveDataFilter::new` and skipped when invalid.
	pub CustomPatterns:Vec<String>,

	/// Include the built-in password, token, secret, api/private key,
	/// Bearer and credential patterns.
	pub IncludeStandardPatterns:bool,
}

impl Default for SensitiveDataConfig {

	fn default() -> Self {
		Self {
			CustomPatterns:Vec::new(),

			Enabled:true,

			IncludeStandardPatterns:true,
		}
	}
}

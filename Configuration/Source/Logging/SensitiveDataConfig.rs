//! # Air::Logging::SensitiveDataConfig: log redaction settings
//!
//! ## What this is
//!
//! The serializable redaction configuration: enabled flag (default true),
//! custom regex patterns and whether to include standard patterns (default
//! true).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a config struct; the logger owns redaction.

use serde::{Deserialize, Serialize};

/// Sensitive data patterns for redaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensitiveDataConfig {
	/// Enable automatic sensitive data redaction
	pub Enabled:bool,

	/// Custom patterns to redact (regex)
	pub CustomPatterns:Vec<String>,

	/// Standard patterns to include (password, token, secret, etc.)
	pub IncludeStandardPatterns:bool,
}

impl Default for SensitiveDataConfig {
	fn default() -> Self {
		Self {
			Enabled:true,

			CustomPatterns:Vec::new(),

			IncludeStandardPatterns:true,
		}
	}
}

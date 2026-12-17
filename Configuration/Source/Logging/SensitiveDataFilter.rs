//! # Air::Logging::SensitiveDataFilter: log sanitization
//!
//! ## What this is
//!
//! The regex-based redaction filter for log output: default patterns for
//! password/token/secret/api-key/Bearer/credential values, plus custom
//! patterns from `SensitiveDataConfig`, with an enabled switch.
//!
//! ## What it refuses
//!
//! - Nothing locally: an invalid custom regex is skipped at construction
//!   rather than panicking.

use std::sync::Arc;

use crate::{
	Logging::SensitiveDataConfig::SensitiveDataConfig,
	Result,
	dev_log,
};

/// Sensitive data filter for log sanitization
#[derive(Debug, Clone)]
pub struct SensitiveDataFilter {
	enabled:bool,

	patterns:Vec<regex::Regex>,
}

impl Default for SensitiveDataFilter {
	fn default() -> Self {
		let Patterns = [
			r"(?i)password[=[:space:]]+\S+",
			r"(?i)token[=[:space:]]+\S+",
			r"(?i)secret[=[:space:]]+\S+",
			r"(?i)(api|private)[_-]?key[=[:space:]]+\S+",
			r"(?i)authorization[=[:space:]]+Bearer[[:space:]]+\S+",
			r"(?i)credential[=[:space:]]+\S+",
		];

		let patterns = Patterns
			.iter()
			.filter_map(|Pattern| regex::Regex::new(*Pattern).ok())
			.collect();

		Self { enabled:true, patterns }
	}
}

impl SensitiveDataFilter {
	pub fn new(Config:SensitiveDataConfig) -> Result<Self> {
		let mut filter = Self::default();

		filter.enabled = Config.Enabled;

		if !Config.IncludeStandardPatterns {
			filter.patterns.clear();
		}

		// Add custom patterns
		for pattern in &Config.CustomPatterns {
			match regex::Regex::new(pattern) {
				Ok(re) => filter.patterns.push(re),

				Err(e) => {
					dev_log!(
						"air",
						"warn: [Logging] Failed to compile custom regex '{}': \
						 {}",
						pattern,
						e
					)
				},
			}
		}

		Ok(filter)
	}

	/// Filter sensitive data from a string
	pub fn Filter(&self, input:&str) -> String {
		if !self.enabled {
			return input.to_string();
		}

		let mut filtered = input.to_string();

		for pattern in &self.patterns {
			filtered = pattern.replace_all(&filtered, "[REDACTED]").to_string();
		}

		filtered
	}
}

//! # LibraryAir::Logging::SensitiveDataFilter: log sanitization
//!
//! ## Contract
//!
//! - `SensitiveDataFilter { enabled, patterns }`: regex redaction filter with
//!   six built-in patterns for password, token, secret, api/private key,
//!   `Authorization: Bearer` and credential values.
//! - `SensitiveDataFilter::new(<Config>) -> Result<Self>`: applies `Enabled`,
//!   clears the built-in patterns when `IncludeStandardPatterns` is `false`,
//!   and appends each custom pattern that compiles.
//! - `Filter(&self, <Input>) -> String`: returns `<Input>` unchanged when
//!   disabled; otherwise replaces every pattern match with `[REDACTED]`.
//! - `MUST` return `Ok` from `new` (mechanism: `match` on `Regex::new`); an
//!   invalid custom pattern is logged on tag `air` and skipped.
//!
//! ## Limits
//!
//! - `new` never returns `Err`, although its signature is `Result`.
//! - Redaction is pattern-based and can miss secrets that do not match one of
//!   the configured patterns.
//! - Patterns are applied in order; a later pattern can match text left by an
//!   earlier replacement.

use std::sync::Arc;

use crate::{
	Logging::SensitiveDataConfig::SensitiveDataConfig,
	Result,
	dev_log,
};

/// Regex redaction filter for log sanitization.
#[derive(Debug, Clone)]
pub struct SensitiveDataFilter {

	/// When `false`, `Filter` returns its input unchanged.
	enabled:bool,

	/// Compiled patterns applied in order by `Filter`.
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

		Self {
			enabled:true,

			patterns:Patterns
				.iter()
				.filter_map(|Pattern| regex::Regex::new(*Pattern).ok())
				.collect(),
		}
	}
}

impl SensitiveDataFilter {

	/// Build a filter from `Config`; an invalid custom pattern is logged and
	/// skipped.
	///
	/// Always returns `Ok`; the `Result` is part of the constructor signature.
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

	/// Replace every match of each pattern with `[REDACTED]`; return `input`
	/// unchanged when the filter is disabled.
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

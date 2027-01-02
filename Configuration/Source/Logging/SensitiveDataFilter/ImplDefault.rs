//! # LibraryAir::Logging::SensitiveDataFilter::ImplDefault: `Default` for `LoggingSensitiveDataFilter`

impl Default for LoggingSensitiveDataFilter {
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
			enabled: true,

			patterns: Patterns
				.iter()
				.filter_map(|Pattern| Hosted::Regex::Compile::Fn(*Pattern).ok())
				.collect(),
		}
	}
}

use std::sync::Arc;

use crate::{
	Logging::{
		SensitiveDataConfig::SensitiveDataConfiguration as SensitiveDataConfig,
		SensitiveDataFilter::LoggingSensitiveDataFilter,
	},
	Result,
	dev_log,
};

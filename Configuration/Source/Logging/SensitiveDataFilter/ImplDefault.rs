impl Default for Struct {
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

use std::sync::Arc;
use crate::Logging::SensitiveDataConfig::Struct as SensitiveDataConfig;
use crate::Result;
use crate::dev_log;
use crate::Logging::SensitiveDataFilter::Struct;

//! # LibraryAir::Logging::SensitiveDataFilter::Filter: replace every match of each pattern with `[REDACTED]`; return `input` unchanged when the filter is disabled

impl LoggingSensitiveDataFilter {
	/// Replace every match of each pattern with `[REDACTED]`; return `input`
	/// unchanged when the filter is disabled.
	pub fn Filter(&self, input: &str) -> String {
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

use std::sync::Arc;

use crate::{
	Logging::{
		SensitiveDataConfig::SensitiveDataConfiguration as SensitiveDataConfig,
		SensitiveDataFilter::LoggingSensitiveDataFilter,
	},
	Result,
	dev_log,
};

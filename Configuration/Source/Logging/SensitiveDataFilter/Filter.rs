use std::sync::Arc;
use crate::Logging::SensitiveDataConfig::Struct as SensitiveDataConfig;
use crate::Result;
use crate::dev_log;
use crate::Logging::SensitiveDataFilter::Struct;

impl Struct {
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

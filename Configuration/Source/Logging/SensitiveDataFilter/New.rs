//! # LibraryAir::Logging::SensitiveDataFilter::New: build a filter from `Config`; an invalid custom pattern is logged and skipped

impl LoggingSensitiveDataFilter {
	/// Build a filter from `Config`; an invalid custom pattern is logged and
	/// skipped.
	///
	/// Always returns `Ok`; the `Result` is part of the constructor signature.
	pub fn new(Config: SensitiveDataConfig) -> Result<Self> {
		let mut filter = Self::default();

		filter.enabled = Config.Enabled;

		if !Config.IncludeStandardPatterns {
			filter.patterns.clear();
		}

		// Add custom patterns
		for pattern in &Config.CustomPatterns {
			match Hosted::Regex::Compile::Fn(pattern) {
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

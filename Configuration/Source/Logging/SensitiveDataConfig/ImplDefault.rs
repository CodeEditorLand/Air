//! # LibraryAir::Logging::SensitiveDataConfig::ImplDefault: `Default` for `SensitiveDataConfiguration`

impl Default for SensitiveDataConfiguration {
	fn default() -> Self {
		Self {
			CustomPatterns: Vec::new(),

			Enabled: true,

			IncludeStandardPatterns: true,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Logging::SensitiveDataConfig::SensitiveDataConfiguration;

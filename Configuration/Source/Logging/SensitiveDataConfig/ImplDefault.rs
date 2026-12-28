impl Default for Struct {

	fn default() -> Self {
		Self {
			CustomPatterns:Vec::new(),

			Enabled:true,

			IncludeStandardPatterns:true,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Logging::SensitiveDataConfig::Struct;

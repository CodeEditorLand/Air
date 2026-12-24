impl Struct {
	/// `true` when `version` is compatible with the host version.
	pub fn IsCompatible(&self, version:&APIVersion) -> bool {
		self.CurrentVersion.IsCompatible(version)
	}
}

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct;

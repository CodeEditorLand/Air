//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersionManager::RegisterCompatible: record `version` as compatible when it passes `IsCompatible` and is not already recorded; an incompatible or duplicate version is ignored

impl APIVersionAPIVersionManager {
	/// Record `version` as compatible when it passes `IsCompatible` and is not
	/// already recorded; an incompatible or duplicate version is ignored.
	pub fn RegisterCompatible(&mut self, version: APIVersion) {
		if self.IsCompatible(&version)
			&& !self.CompatibleVersions.contains(&version)
		{
			self.CompatibleVersions.push(version);
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::{
		APIVersion::APIVersionAPIVersion as APIVersion,
		APIVersionManager::APIVersionAPIVersionManager,
	},
	Result,
};

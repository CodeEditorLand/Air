//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersionManager::IsCompatible: `true` when `version` is compatible with the host version

impl APIVersionAPIVersionManager {
	/// `true` when `version` is compatible with the host version.
	pub fn IsCompatible(&self, version: &APIVersion) -> bool {
		self.CurrentVersion.IsCompatible(version)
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

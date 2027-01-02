//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersionManager::Current: the host version used for compatibility checks

impl APIVersionAPIVersionManager {
	/// The host version used for compatibility checks.
	pub fn current(&self) -> &APIVersion { &self.CurrentVersion }
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::{
		APIVersion::APIVersionAPIVersion as APIVersion,
		APIVersionManager::APIVersionAPIVersionManager,
	},
	Result,
};

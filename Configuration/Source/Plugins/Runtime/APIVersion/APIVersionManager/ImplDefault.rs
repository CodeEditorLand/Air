//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersionManager::ImplDefault: `Default` for `APIVersionAPIVersionManager`

impl Default for APIVersionAPIVersionManager {
	fn default() -> Self { Self::new() }
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::APIVersionManager::{
		APIVersionAPIVersionManager as APIVersionManager,
		APIVersionAPIVersionManager,
	},
	Result,
};

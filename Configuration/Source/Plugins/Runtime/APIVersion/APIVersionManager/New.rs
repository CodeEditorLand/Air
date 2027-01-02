//! # LibraryAir::Plugins::Runtime::APIVersion::APIVersionManager::New: create a manager at `APIVersion::current()` with that version recorded as compatible

impl APIVersionAPIVersionManager {
	/// Create a manager at `APIVersion::current()` with that version recorded
	/// as compatible.
	pub fn new() -> Self {
		let current = APIVersion::current();

		Self {
			CompatibleVersions: vec![current.clone()],

			CurrentVersion: current,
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

impl Struct {

	/// The host version used for compatibility checks.
	pub fn current(&self) -> &APIVersion { &self.CurrentVersion }
}

use serde::{Deserialize, Serialize};

use crate::{
	Plugins::Runtime::APIVersion::{
		APIVersion::Struct as APIVersion,
		APIVersionManager::Struct,
	},
	Result,
};

use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct;

impl Struct {
	/// The host version used for compatibility checks.
	pub fn current(&self) -> &APIVersion { &self.CurrentVersion }
}

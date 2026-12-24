use serde::{Deserialize, Serialize};
use crate::Result;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct as APIVersionManager;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}

impl Struct {
	/// Check metadata, Air version and API version compatibility; returns
	/// `Invalid` with the error text on the first failure, else `Valid`.
	pub fn ValidatePlugin(&self, plugin:&dyn Plugin) -> PluginValidationResult {
		let metadata = plugin.metadata();

		// Validate metadata
		match self.ValidatePluginMetadata(metadata) {
			Err(e) => {
				return PluginValidationResult::Invalid(e.to_string());
			},

			Ok(_) => {},
		}

		// Check version compatibility
		match self.CheckAirVersionCompatibility(metadata) {
			Err(e) => {
				return PluginValidationResult::Invalid(format!(
					"Version compatibility error: {}",
					e
				));
			},

			Ok(_) => {},
		}

		// Check API version compatibility
		match self.CheckAPIVersionCompatibility(metadata) {
			Err(e) => {
				return PluginValidationResult::Invalid(format!(
					"API version compatibility error: {}",
					e
				));
			},

			Ok(_) => {},
		}

		PluginValidationResult::Valid
	}
}

use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use crate::AirError;
use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Runtime::APIVersion::APIVersionManager::Struct as APIVersionManager;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginInfo::Struct as PluginInfo;
use crate::Plugins::Runtime::PluginLoader::PluginLoader::Struct as PluginLoader;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Model::PluginMessage::Struct as PluginMessage;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Contract::PluginPermission::Enum as PluginPermission;
use crate::Plugins::Model::PluginRegistry::Struct as PluginRegistry;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Plugins::Model::PluginState::Enum as PluginState;
use crate::Plugins::Model::PluginValidationResult::Enum as PluginValidationResult;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::PluginManager::Struct;

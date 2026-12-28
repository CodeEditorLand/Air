impl Struct {

	/// Check metadata, Air version and API version compatibility and the
	/// declared capabilities and permissions; returns `Invalid` with the
	/// error text on the first failure, else `Valid`.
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

		// Validate declared capabilities and permissions
		if let Err(e) = self.ValidateCapabilitiesAndPermissions(plugin) {
			return PluginValidationResult::Invalid(format!(
				"Permission validation error: {}",

				e
			));
		}

		PluginValidationResult::Valid
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use chrono::Utc;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::Trait as Plugin,
			PluginManifest::Struct as PluginManifest,
			PluginMetadata::Struct as PluginMetadata,
			PluginPermission::Enum as PluginPermission,
		},
		Model::{
			PluginInfo::Struct as PluginInfo,
			PluginMessage::Struct as PluginMessage,
			PluginRegistry::Struct as PluginRegistry,
			PluginState::Enum as PluginState,
			PluginValidationResult::Enum as PluginValidationResult,
		},
		Runtime::{
			APIVersion::{
				APIVersion::Struct as APIVersion,
				APIVersionManager::Struct as APIVersionManager,
			},
			PluginLoader::PluginLoader::Struct as PluginLoader,
			PluginManager::Struct,
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

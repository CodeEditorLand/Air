//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Get::ValidatePlugin: check metadata, Air version and API version compatibility and the declared capabilities and permissions; returns `Invalid` with the error text on the first failure, else `Valid`

impl RuntimePluginManager {
	/// Check metadata, Air version and API version compatibility and the
	/// declared capabilities and permissions; returns `Invalid` with the
	/// error text on the first failure, else `Valid`.
	pub fn ValidatePlugin(
		&self,

		plugin: &dyn Plugin,
	) -> PluginValidationResult {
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

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
			PluginPermission::ContractPluginPermission as PluginPermission,
		},
		Model::{
			PluginInfo::ModelPluginInfo as PluginInfo,
			PluginMessage::ModelPluginMessage as PluginMessage,
			PluginRegistry::ModelPluginRegistry as PluginRegistry,
			PluginState::ModelPluginState as PluginState,
			PluginValidationResult::ModelPluginValidationResult as PluginValidationResult,
		},
		Runtime::{
			APIVersion::{
				APIVersion::APIVersionAPIVersion as APIVersion,
				APIVersionManager::APIVersionAPIVersionManager as APIVersionManager,
			},
			PluginLoader::PluginLoader::PluginLoaderPluginLoader as PluginLoader,
			PluginManager::RuntimePluginManager,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

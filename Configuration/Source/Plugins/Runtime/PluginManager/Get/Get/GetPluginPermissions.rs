//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Get::GetPluginPermissions: return the plugin's `permissions`

impl RuntimePluginManager {
	/// Return the plugin's `permissions`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id.
	pub async fn GetPluginPermissions(
		&self,

		plugin_id: &str,
	) -> Result<Vec<PluginPermission>> {
		self.plugins
			.read(plugin_id, |_, registry| registry.plugin.permissions())
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})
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

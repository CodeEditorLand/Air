//! # LibraryAir::Plugins::Runtime::PluginManager::Stop::Check::GetPluginState: await the plugin's `GetState`; `AirError::Plugin` for an unknown id

impl RuntimePluginManager {
	/// Await the plugin's `GetState`; `AirError::Plugin` for an unknown id.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id, or the plugin's own
	/// error from `GetState`.
	pub async fn GetPluginState(
		&self,

		plugin_id: &str,
	) -> Result<serde_json::Value> {
		let plugin = self
			.plugins
			.read(plugin_id, |_, registry| registry.plugin.clone())
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})?;

		plugin.GetState().await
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

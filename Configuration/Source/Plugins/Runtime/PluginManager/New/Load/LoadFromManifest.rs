//! # LibraryAir::Plugins::Runtime::PluginManager::New::Load::LoadFromManifest: read the plugin manifest at `path` and return its plugin id; refuses an unreadable file, an invalid manifest or an empty id

impl RuntimePluginManager {
	/// Read the plugin manifest at `path` and return its plugin id; refuses an
	/// unreadable file, an invalid manifest or an empty id.
	pub async fn LoadFromManifest(&self, path: &str) -> Result<String> {
		dev_log!(
			"extensions",
			"[PluginManager] Loading plugin from manifest: {}",
			path
		);

		let Text = tokio::fs::read_to_string(path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read plugin manifest {}: {}",
				path, e
			))
		})?;

		let Manifest =
			serde_json::from_str::<PluginManifest>(&Text).map_err(|e| {
				AirError::Serialization(format!(
					"Invalid plugin manifest {}: {}",
					path, e
				))
			})?;

		let plugin_id = Manifest.plugin.id.clone();

		if plugin_id.is_empty() {
			return Err(AirError::Plugin(format!(
				"Plugin manifest {} has an empty id",
				path
			)));
		}

		Ok(plugin_id)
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

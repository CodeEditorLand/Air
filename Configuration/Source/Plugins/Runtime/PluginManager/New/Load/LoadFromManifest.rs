impl Struct {

	/// Read the plugin manifest at `path` and return its plugin id; refuses an
	/// unreadable file, an invalid manifest or an empty id.
	pub async fn LoadFromManifest(&self, path:&str) -> Result<String> {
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

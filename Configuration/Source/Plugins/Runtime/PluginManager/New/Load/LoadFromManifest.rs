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

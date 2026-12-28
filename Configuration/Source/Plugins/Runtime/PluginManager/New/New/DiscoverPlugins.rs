impl Struct {

	/// Discover plugins in `directory` through `PluginLoader::DiscoverInPath`
	/// and return their plugin ids.
	pub async fn DiscoverPlugins(&self, directory:&str) -> Result<Vec<String>> {
		dev_log!(
			"extensions",

			"[PluginManager] Discovering plugins in directory: {}",

			directory
		);

		let Loader = PluginLoader::new();

		let Discovered = Loader.DiscoverInPath(directory).await?;

		Ok(Discovered.into_iter().map(|Each| Each.plugin_id).collect())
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

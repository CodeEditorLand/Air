//! # LibraryAir::Plugins::Runtime::PluginManager::New::New::DiscoverPlugins: discover plugins in `directory` through `PluginLoader::DiscoverInPath` and return their plugin ids

impl RuntimePluginManager {
	/// Discover plugins in `directory` through `PluginLoader::DiscoverInPath`
	/// and return their plugin ids.
	pub async fn DiscoverPlugins(
		&self,

		directory: &str,
	) -> Result<Vec<String>> {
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

//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Get::ValidateAllPlugins: run `ValidatePlugin` for every registered plugin and return `(id, result)` pairs in scan order

impl RuntimePluginManager {
	/// Run `ValidatePlugin` for every registered plugin and return `(id,
	/// result)` pairs in scan order.
	pub async fn ValidateAllPlugins(
		&self,
	) -> Vec<(String, PluginValidationResult)> {
		let mut Entries: Vec<(String, Arc<Box<dyn Plugin>>)> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			Entries.push((id.clone(), registry.plugin.clone()));

			std::ops::ControlFlow::Continue(())
		});

		let mut results = vec![];

		for (id, plugin) in Entries {
			results.push((id, self.ValidatePlugin(plugin.as_ref().as_ref())));
		}

		results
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

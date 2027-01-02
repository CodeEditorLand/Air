//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Resolve::ResolveLoadOrder: return plugin ids in dependency order (dependencies before dependants) via a depth-first walk; optional dependencies are ignored

impl RuntimePluginManager {
	/// Return plugin ids in dependency order (dependencies before dependants)
	/// via a depth-first walk; optional dependencies are ignored.
	///
	/// # Errors
	///
	/// Returns the error from `VisitPluginForLoadOrder` when a registry read
	/// fails.
	pub async fn ResolveLoadOrder(&self) -> Result<Vec<String>> {
		// Depth-first post-order over non-optional dependencies.
		let mut visited = BBTreeSet::new();

		let mut order = vec![];

		let mut PluginIDs: Vec<String> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |ID, _| {
			PluginIDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for plugin_id in &PluginIDs {
			self.VisitPluginForLoadOrder(
				plugin_id,
				&mut visited,
				&mut order,
				&self.plugins,
			)?;
		}

		Ok(order)
	}
}

use std::{sync::Arc, time::Duration};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use bbtree::unsync::BBTreeSet;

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

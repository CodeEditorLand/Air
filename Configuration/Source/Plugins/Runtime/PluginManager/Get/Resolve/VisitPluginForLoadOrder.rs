//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Resolve::VisitPluginForLoadOrder: depth-first visit: recurse into non-optional dependencies, then append `plugin_id` to `order`; an already visited id returns immediately

impl RuntimePluginManager {
	/// Depth-first visit: recurse into non-optional dependencies, then append
	/// `plugin_id` to `order`; an already visited id returns immediately.
	///
	/// # Errors
	///
	/// Returns the error from reading the plugin's registry entry or from a
	/// dependency visit.
	pub fn VisitPluginForLoadOrder(
		&self,

		plugin_id: &str,

		visited: &mut BBTreeSet<String>,

		order: &mut Vec<String>,

		plugins: &BBTreeMap<String, PluginRegistry>,
	) -> Result<()> {
		if visited.contains(plugin_id) {
			return Ok(());
		}

		visited.insert(plugin_id.to_string());

		let Dependencies: Vec<String> = A!(plugins.read(plugin_id, |_, registry| {
			registry
				.plugin
				.metadata()
				.dependencies
				.iter()
				.filter(|dep| !dep.optional)
				.map(|dep| dep.PluginID.clone())
				.collect()
		}) |> Default);

		for dep in Dependencies {
			self.VisitPluginForLoadOrder(&dep, visited, order, plugins)?;
		}

		order.push(plugin_id.to_string());

		Ok(())
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::{BBTreeMap, unsync::BBTreeSet};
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

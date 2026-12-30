impl Struct {
	/// Depth-first visit: recurse into non-optional dependencies, then append
	/// `plugin_id` to `order`; an already visited id returns immediately.
	///
	/// # Errors
	///
	/// Returns the error from reading the plugin's registry entry or from a
	/// dependency visit.
	pub fn VisitPluginForLoadOrder(
		&self,

		plugin_id:&str,

		visited:&mut BBTreeSet<String>,

		order:&mut Vec<String>,

		plugins:&BBTreeMap<String, PluginRegistry>,
	) -> Result<()> {
		if visited.contains(plugin_id) {
			return Ok(());
		}

		visited.insert(plugin_id.to_string());

		let Dependencies:Vec<String> = A!(plugins.read(plugin_id, |_, registry| {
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

use bbtree::unsync::BBTreeSet;

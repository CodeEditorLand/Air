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

		visited:&mut std::collections::HashSet<String>,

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

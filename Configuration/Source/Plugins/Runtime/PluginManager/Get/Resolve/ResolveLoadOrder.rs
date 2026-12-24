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
	/// Return plugin ids in dependency order (dependencies before dependants)
	/// via a depth-first walk; optional dependencies are ignored.
	///
	/// # Errors
	///
	/// Returns the error from `VisitPluginForLoadOrder` when a registry read
	/// fails.
	pub async fn ResolveLoadOrder(&self) -> Result<Vec<String>> {
		// Depth-first post-order over non-optional dependencies.
		let mut visited = std::collections::HashSet::new();

		let mut order = vec![];

		let mut PluginIDs:Vec<String> = Vec::new();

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

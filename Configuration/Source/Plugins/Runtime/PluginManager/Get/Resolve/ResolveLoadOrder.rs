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

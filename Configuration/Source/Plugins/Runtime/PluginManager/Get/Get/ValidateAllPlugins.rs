impl Struct {

	/// Run `ValidatePlugin` for every registered plugin and return `(id,
	/// result)` pairs in scan order.
	pub async fn ValidateAllPlugins(
		&self,
	) -> Vec<(String, PluginValidationResult)> {
		let mut Entries:Vec<(String, Arc<Box<dyn Plugin>>)> = Vec::new();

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

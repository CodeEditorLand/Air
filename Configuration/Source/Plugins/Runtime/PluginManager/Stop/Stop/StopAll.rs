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
	/// Stop every registered plugin in reverse map scan order; per-plugin
	/// failures are logged and `Ok(())` is always returned.
	pub async fn StopAll(&self) -> Result<()> {
		let mut PluginIDs:Vec<String> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |ID, _| {
			PluginIDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",
			"[PluginManager] Stopping {} plugins",
			PluginIDs.len()
		);

		// Reverse scan order; this is not a dependency order.
		for plugin_id in PluginIDs.into_iter().rev() {
			match self.stop(&plugin_id).await {
				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Failed to stop plugin {}: {}",
						plugin_id,
						e
					);
				},

				Ok(_) => {},
			}
		}

		Ok(())
	}
}

impl Struct {

	/// Start every registered plugin in map scan order; per-plugin failures
	/// are logged and `Ok(())` is always returned.
	pub async fn StartAll(&self) -> Result<()> {
		let mut PluginIDs:Vec<String> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |ID, _| {
			PluginIDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",

			"[PluginManager] Starting {} plugins",

			PluginIDs.len()
		);

		for PluginID in PluginIDs {
			match self.start(&PluginID).await {
				Err(e) => {
					dev_log!(
						"extensions",

						"warn: [PluginManager] Failed to start plugin {}: {}",

						PluginID,

						e
					);
				},

				Ok(_) => {},
			}
		}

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

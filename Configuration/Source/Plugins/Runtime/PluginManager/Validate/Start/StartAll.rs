//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Start::StartAll: start every registered plugin in map scan order; per-plugin failures are logged and `Ok(())` is always returned

impl RuntimePluginManager {
	/// Start every registered plugin in map scan order; per-plugin failures
	/// are logged and `Ok(())` is always returned.
	pub async fn StartAll(&self) -> Result<()> {
		let mut PluginIDs: Vec<String> = Vec::new();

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

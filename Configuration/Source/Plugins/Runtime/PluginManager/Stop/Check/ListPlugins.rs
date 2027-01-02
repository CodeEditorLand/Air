//! # LibraryAir::Plugins::Runtime::PluginManager::Stop::Check::ListPlugins: list every registered plugin with its metadata, state, uptime from `StartedAt` (0 when unset) and last error

impl RuntimePluginManager {
	/// List every registered plugin with its metadata, state, uptime from
	/// `StartedAt` (0 when unset) and last error.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn ListPlugins(&self) -> Result<Vec<PluginInfo>> {
		let mut result = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			let metadata = registry.plugin.metadata().clone();

			result.push(PluginInfo {
				UptimeSecs: registry
					.StartedAt
					.map(|t| (Utc::now() - t).num_seconds() as u64)
					.unwrap_or(0),
				error: registry.error.clone(),
				id: id.clone(),
				metadata,
				state: registry.state,
			});

			std::ops::ControlFlow::Continue(())
		});

		Ok(result)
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

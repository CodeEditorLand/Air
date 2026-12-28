impl Struct {

	/// List every registered plugin with its metadata, state, uptime from
	/// `StartedAt` (0 when unset) and last error.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn ListPlugins(&self) -> Result<Vec<PluginInfo>> {
		let mut result = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			let metadata = registry.plugin.metadata().clone();

			result.push(PluginInfo {
				UptimeSecs:registry
					.StartedAt
					.map(|t| (Utc::now() - t).num_seconds() as u64)
					.unwrap_or(0),
				error:registry.error.clone(),
				id:id.clone(),
				metadata,
				state:registry.state,
			});

			std::ops::ControlFlow::Continue(())
		});

		Ok(result)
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

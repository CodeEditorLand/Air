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

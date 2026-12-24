impl Struct {
	/// Log a warning for each write-filesystem or network permission
	/// requested; nothing is denied.
	///
	/// Always returns `Ok(())`.
	pub fn ValidateCapabilitiesAndPermissions(
		&self,

		plugin:&dyn Plugin,
	) -> Result<()> {
		let permissions = plugin.permissions();

		// Warn on write-filesystem and network requests; nothing is denied.
		for permission in &permissions {
			match permission {
				PluginPermission::Filesystem { write, .. } if *write => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Plugin {} requests filesystem \
						 write access",
						plugin.metadata().id
					);
				},

				PluginPermission::Network { .. } => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Plugin {} requests network \
						 access",
						plugin.metadata().id
					);
				},

				_ => {},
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

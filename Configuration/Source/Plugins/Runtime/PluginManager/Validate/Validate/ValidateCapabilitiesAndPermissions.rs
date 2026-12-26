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

impl Struct {
	/// Register a plugin: validate metadata, Air version, API version and
	/// dependencies, await `OnLoad` under `StartupTimeout`, and store it as
	/// `Loaded`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when a check fails, or the hook's own error
	/// when `OnLoad` fails or times out.
	pub async fn register(&self, plugin:Arc<Box<dyn Plugin>>) -> Result<()> {
		let metadata = plugin.metadata();

		dev_log!(
			"extensions",
			"[PluginManager] Registering plugin: {} v{}",
			metadata.name,
			metadata.version
		);

		// Validate plugin metadata
		self.ValidatePluginMetadata(metadata)?;

		// Check Air version compatibility
		self.CheckAirVersionCompatibility(metadata)?;

		// Check API version compatibility
		self.CheckAPIVersionCompatibility(metadata)?;

		// Check dependencies
		self.CheckDependencies(metadata).await?;

		// Validate plugin capabilities and permissions
		self.ValidateCapabilitiesAndPermissions(plugin.as_ref().as_ref())?;

		// Setup sandbox configuration
		let sandbox = if self.EnableSandbox {
			plugin.SandboxConfig()
		} else {
			PluginSandboxConfig { enabled:false, ..Default::default() }
		};

		if sandbox.enabled {
			dev_log!(
				"extensions",
				"warn: [PluginManager] Plugin {} has an advisory sandbox \
				 config (enabled): Air applies no OS-level \
				 memory/CPU/network/filesystem/timeout isolation",
				metadata.id
			);
		}

		// Load plugin with timeout
		let LoadResult =
			tokio::time::timeout(self.StartupTimeout, plugin.OnLoad()).await;

		let _load_result = LoadResult
			.map_err(|_| {
				AirError::Plugin(format!(
					"Plugin {} load timeout after {:?}",
					metadata.name, self.StartupTimeout
				))
			})?
			.map_err(|e| {
				dev_log!(
					"extensions",
					"error: [PluginManager] Failed to load plugin {}: {}",
					metadata.name,
					e
				);

				e
			})?;

		// Register in map
		let _ = self.plugins.insert(
			metadata.id.clone(),
			PluginRegistry {
				LoadedAt:Some(Utc::now()),
				StartedAt:None,
				error:None,
				plugin:plugin.clone(),
				sandbox,
				state:PluginState::Loaded,
			},
		);

		dev_log!(
			"extensions",
			"[PluginManager] Plugin registered: {}",
			metadata.name
		);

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

impl Struct {
	/// Refuse an empty id, an id over 100 bytes or with characters outside
	/// alphanumeric, `-` and `_`, and an empty name, version or author.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failed check.
	pub fn ValidatePluginMetadata(
		&self,

		metadata:&PluginMetadata,
	) -> Result<()> {
		if metadata.id.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin ID cannot be empty".to_string(),
			));
		}

		if metadata.id.len() > 100 {
			return Err(crate::AirError::Plugin(
				"Plugin ID too long (max 100 characters)".to_string(),
			));
		}

		if !metadata
			.id
			.chars()
			.all(|c| c.is_alphanumeric() || c == '-' || c == '_')
		{
			return Err(crate::AirError::Plugin(
				"Plugin ID contains invalid characters".to_string(),
			));
		}

		if metadata.name.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin name cannot be empty".to_string(),
			));
		}

		if metadata.version.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin version cannot be empty".to_string(),
			));
		}

		if metadata.author.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin author cannot be empty".to_string(),
			));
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

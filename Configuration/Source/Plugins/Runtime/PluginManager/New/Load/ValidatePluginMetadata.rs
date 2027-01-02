//! # LibraryAir::Plugins::Runtime::PluginManager::New::Load::ValidatePluginMetadata: refuse an empty id, an id over 100 bytes or with characters outside alphanumeric, `-` and `_`, and an empty name, version or author

impl RuntimePluginManager {
	/// Refuse an empty id, an id over 100 bytes or with characters outside
	/// alphanumeric, `-` and `_`, and an empty name, version or author.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failed check.
	pub fn ValidatePluginMetadata(
		&self,

		metadata: &PluginMetadata,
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

//! # LibraryAir::Plugins::Runtime::PluginManager::Validate::Validate::CheckAPIVersionCompatibility: refuse a plugin whose declared API version is not compatible with the host API version

impl RuntimePluginManager {
	/// Refuse a plugin whose declared API version is not compatible with the
	/// host API version.
	///
	/// The target API version comes from an `api:<major.minor.patch>` entry in
	/// `Metadata.capabilities`; a plugin that declares none is treated as
	/// targeting `APIVersion::current()`. The declared version is parsed with
	/// `APIVersion::parse` and compared with `APIVersionManager::IsCompatible`
	/// against the host API version.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when the declared version cannot be parsed
	/// or is not compatible with the host API version.
	pub fn CheckAPIVersionCompatibility(
		&self,

		Metadata: &PluginMetadata,
	) -> Result<()> {
		let PluginAPI = match Metadata
			.capabilities
			.iter()
			.find_map(|Capability| Capability.strip_prefix("api:"))
		{
			Some(Version) => {
				APIVersion::parse(Version).map_err(|e| {
					AirError::Plugin(format!(
						"Plugin {} declares an invalid API version \
						 '{}': {}",
						Metadata.id, Version, e
					))
				})?
			},

			None => APIVersion::current(),
		};

		let HostAPI = APIVersionManager::new();

		if !HostAPI.IsCompatible(&PluginAPI) {
			let Current = HostAPI.current();

			return Err(AirError::Plugin(format!(
				"Plugin {} targets API version {}.{}.{}, incompatible with \
				 host API {}.{}.{}",
				Metadata.id,
				PluginAPI.major,
				PluginAPI.minor,
				PluginAPI.patch,
				Current.major,
				Current.minor,
				Current.patch
			)));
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

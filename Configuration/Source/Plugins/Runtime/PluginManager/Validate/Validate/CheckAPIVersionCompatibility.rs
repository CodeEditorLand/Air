impl Struct {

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

		Metadata:&PluginMetadata,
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

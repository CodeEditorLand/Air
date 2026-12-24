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

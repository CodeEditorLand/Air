impl Struct {

	/// Create a manager for `AirVersion` with the given sandbox flag and
	/// startup and operation timeouts in seconds.
	pub fn WithConfig(
		AirVersion:String,

		EnableSandbox:bool,

		StartupTimeoutSecs:u64,

		OperationTimeoutSecs:u64,
	) -> Self {
		Self {
			AirVersion,

			EnableSandbox,

			MessageQueue:Arc::new(RwLock::new(Vec::new())),

			OperationTimeout:Duration::from_secs(OperationTimeoutSecs),

			StartupTimeout:Duration::from_secs(StartupTimeoutSecs),

			plugins:Arc::new(BBTreeMap::new()),
		}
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

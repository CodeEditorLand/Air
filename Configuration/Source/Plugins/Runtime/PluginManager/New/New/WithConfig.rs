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

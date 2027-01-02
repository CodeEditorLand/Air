//! # LibraryAir::Plugins::Runtime::PluginManager::New::New::WithConfig: create a manager for `AirVersion` with the given sandbox flag and startup and operation timeouts in seconds

impl RuntimePluginManager {
	/// Create a manager for `AirVersion` with the given sandbox flag and
	/// startup and operation timeouts in seconds.
	pub fn WithConfig(
		AirVersion: String,

		EnableSandbox: bool,

		StartupTimeoutSecs: u64,

		OperationTimeoutSecs: u64,
	) -> Self {
		Self {
			AirVersion,

			EnableSandbox,

			MessageQueue: Arc::new(RwLock::new(Vec::new())),

			OperationTimeout: Duration::from_secs(OperationTimeoutSecs),

			StartupTimeout: Duration::from_secs(StartupTimeoutSecs),

			plugins: Arc::new(BBTreeMap::new()),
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

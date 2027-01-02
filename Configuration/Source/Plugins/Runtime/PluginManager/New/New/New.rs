//! # LibraryAir::Plugins::Runtime::PluginManager::New::New::New: create a manager for `AirVersion` with sandbox enabled and timeouts of 30 s startup and 60 s operation

impl RuntimePluginManager {
	/// Create a manager for `AirVersion` with sandbox enabled and timeouts of
	/// 30 s startup and 60 s operation.
	pub fn new(AirVersion: String) -> Self {
		Self {
			AirVersion,

			EnableSandbox: true,

			MessageQueue: Arc::new(RwLock::new(Vec::new())),

			OperationTimeout: Duration::from_secs(60),

			StartupTimeout: Duration::from_secs(30),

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

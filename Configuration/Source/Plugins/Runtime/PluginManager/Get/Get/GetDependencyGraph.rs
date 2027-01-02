//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Get::GetDependencyGraph: return a JSON object mapping each plugin id to the list of dependency ids

impl RuntimePluginManager {
	/// Return a JSON object mapping each plugin id to the list of dependency
	/// ids.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn GetDependencyGraph(&self) -> Result<serde_json::Value> {
		let mut graph = serde_json::Map::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			let metadata = registry.plugin.metadata();

			let dependencies: Vec<String> = metadata
				.dependencies
				.iter()
				.map(|d| d.PluginID.clone())
				.collect();

			graph.insert(id.clone(), serde_json::json!(dependencies));

			std::ops::ControlFlow::Continue(())
		});

		Ok(serde_json::Value::Object(graph))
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

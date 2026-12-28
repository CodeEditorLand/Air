impl Struct {

	/// Return a JSON object mapping each plugin id to the list of dependency
	/// ids.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn GetDependencyGraph(&self) -> Result<serde_json::Value> {
		let mut graph = serde_json::Map::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			let metadata = registry.plugin.metadata();

			let dependencies:Vec<String> = metadata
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

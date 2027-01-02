//! # LibraryAir::Plugins::Runtime::PluginManager::Get::Resolve::VersionSatisfies: compare dot-separated components left to right: `true` at the first greater component, `false` at the first lesser one, `true` when all are equal and skip unparsable components

impl RuntimePluginManager {
	/// Compare dot-separated components left to right; return `true` at the
	/// first component where `actual` is greater, `false` where it is less,
	/// `true` when all components are equal, and skip any component that
	/// fails to parse.
	pub fn VersionSatisfies(&self, actual: &str, required: &str) -> bool {
		let ActualParts: Vec<&str> = actual.split('.').collect();

		let RequiredParts: Vec<&str> = required.split('.').collect();

		for (i, required_part) in RequiredParts.iter().enumerate() {
			match (
				ActualParts.get(i).unwrap_or(&"0").parse::<u32>(),
				required_part.parse::<u32>(),
			) {
				(Ok(a), Ok(r)) => {
					if a > r {
						return true;
					} else if a < r {
						return false;
					}
				},

				_ => {},
			}
		}

		true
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

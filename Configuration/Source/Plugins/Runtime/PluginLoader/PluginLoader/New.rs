//! # LibraryAir::Plugins::Runtime::PluginLoader::PluginLoader::New: create a loader with `/usr/local/lib/Air/plugins` and `~/.local/share/Air/plugins` as discovery paths

impl PluginLoaderPluginLoader {
	/// Create a loader with `/usr/local/lib/Air/plugins` and
	/// `~/.local/share/Air/plugins` as discovery paths.
	pub fn new() -> Self {
		Self {
			PluginPaths: vec![
				"/usr/local/lib/Air/plugins".to_string(),
				"~/.local/share/Air/plugins".to_string(),
			],
		}
	}
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::PluginLoader::PluginLoaderPluginLoader,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

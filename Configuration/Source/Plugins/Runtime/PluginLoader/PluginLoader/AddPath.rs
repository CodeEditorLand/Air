//! # LibraryAir::Plugins::Runtime::PluginLoader::PluginLoader::AddPath: append `path` to the discovery paths

impl PluginLoaderPluginLoader {
	/// Append `path` to the discovery paths.
	pub fn AddPath(&mut self, path: String) { self.PluginPaths.push(path); }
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

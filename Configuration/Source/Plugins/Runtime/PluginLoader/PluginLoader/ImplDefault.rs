//! # LibraryAir::Plugins::Runtime::PluginLoader::PluginLoader::ImplDefault: `Default` for `PluginLoaderPluginLoader`

impl Default for PluginLoaderPluginLoader {
	fn default() -> Self { Self::new() }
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
			PluginLoader::PluginLoader::{
				PluginLoaderPluginLoader as PluginLoader,
				PluginLoaderPluginLoader,
			},
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

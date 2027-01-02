//! # LibraryAir::Plugins::Runtime::PluginLoader::PluginLoader: plugin loader for discovering and loading plugins

pub mod New;

pub mod AddPath;

pub mod DiscoverAll;

pub mod DiscoverInPath;

pub mod LoadFromDiscovery;

pub mod ImplDefault;

/// Plugin loader for discovering and loading plugins.
pub struct PluginLoaderPluginLoader {
	/// Directories searched by `DiscoverAll`, in order.
	PluginPaths: Vec<String>,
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
		Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	},
	Result,
	dev_log,
};

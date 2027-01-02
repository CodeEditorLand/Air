//! # LibraryAir::Plugins::Runtime::PluginLoader::LoadedPlugin::ImplPluginHooks: `PluginHooks` for `PluginLoaderLoadedPlugin`

#[async_trait]
impl PluginHooks for PluginLoaderLoadedPlugin {
	async fn OnLoad(&self) -> Result<()> {
		// Loading a native-executable plugin starts it; a manifest-only plugin
		// refuses here instead of pretending it loaded.
		self.Spawn().await
	}

	async fn OnStart(&self) -> Result<()> { self.Spawn().await }

	async fn OnStop(&self) -> Result<()> { self.Stop().await }

	async fn OnUnload(&self) -> Result<()> { self.Stop().await }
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
			PluginLoader::LoadedPlugin::{
				PluginLoaderLoadedPlugin as LoadedPlugin,
				PluginLoaderLoadedPlugin,
			},
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

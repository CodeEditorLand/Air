#[async_trait]
impl PluginHooks for Struct {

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
			Plugin::Trait as Plugin,
			PluginHooks::Trait as PluginHooks,
			PluginManifest::Struct as PluginManifest,
			PluginMetadata::Struct as PluginMetadata,
		},
		Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::LoadedPlugin::{Struct as LoadedPlugin, Struct},
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

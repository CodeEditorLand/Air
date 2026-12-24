use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};
use async_trait::async_trait;
use crate::AirError;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct as LoadedPlugin;
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct;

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

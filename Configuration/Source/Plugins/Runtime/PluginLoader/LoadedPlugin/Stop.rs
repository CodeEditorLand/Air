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
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct;

impl Struct {
	/// Kills and reaps the running child, if any.
	pub async fn Stop(&self) -> Result<()> {
		let mut Guard = self.child.lock().await;

		if let Some(mut Child) = Guard.take() {
			if let Err(Error) = Child.start_kill() {
				return Err(AirError::Plugin(format!(
					"plugin '{}' main process could not be stopped: {Error}",
					self.metadata.id
				)));
			}

			let _ = Child.wait().await;
		}

		Ok(())
	}
}

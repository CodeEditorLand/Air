impl Struct {

	/// Kills and reaps the running child, if any.
	///
	/// When a sandbox guard is live it is terminated first, so the whole
	/// Windows job or Unix process group dies and grandchild processes cannot
	/// outlive the plugin; the direct child is then killed (a failure is
	/// tolerated only when the sandbox already signalled it) and awaited, and
	/// the guard is dropped.
	pub async fn Stop(&self) -> Result<()> {
		let mut Guard = self.child.lock().await;

		if let Some(mut Child) = Guard.take() {
			let SandboxGuard = self.sandbox_guard.lock().await.take();

			let Sandboxed = SandboxGuard.is_some();

			if let Some(SandboxGuard) = SandboxGuard.as_ref() {
				let _ = SandboxGuard.Terminate();
			}

			if let Err(Error) = Child.start_kill() {
				if !Sandboxed {
					return Err(AirError::Plugin(format!(
						"plugin '{}' main process could not be stopped: {Error}",

						self.metadata.id
					)));
				}
			}

			let _ = Child.wait().await;

			drop(SandboxGuard);
		}

		Ok(())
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
			Plugin::Trait as Plugin,
			PluginHooks::Trait as PluginHooks,
			PluginManifest::Struct as PluginManifest,
			PluginMetadata::Struct as PluginMetadata,
		},
		Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::LoadedPlugin::Struct,
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

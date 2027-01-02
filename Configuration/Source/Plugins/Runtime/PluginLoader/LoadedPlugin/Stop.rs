//! # LibraryAir::Plugins::Runtime::PluginLoader::LoadedPlugin::Stop: kills and reaps the running child, if any

impl PluginLoaderLoadedPlugin {
	/// Kills and reaps the running child, if any.
	///
	/// When a sandbox guard is live it is terminated first, so the whole
	/// Windows job or Unix process group dies and grandchild processes cannot
	/// outlive the plugin; the direct child is then terminated through the
	/// `Hosted::Process::Child` owner and awaited, and the guard is dropped.
	pub async fn Stop(&self) -> Result<()> {
		let mut Guard = self.child.lock().await;

		if let Some(mut Child) = Guard.take() {
			let SandboxGuard = self.sandbox_guard.lock().await.take();

			if let Some(SandboxGuard) = SandboxGuard.as_ref() {
				let _ = SandboxGuard.Terminate();
			}

			Child.Terminate();

			let _ = Child.Wait().await;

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
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::LoadedPlugin::PluginLoaderLoadedPlugin,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

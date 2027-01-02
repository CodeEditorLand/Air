//! # LibraryAir::Plugins::Runtime::PluginLoader::LoadedPlugin::Stop: kills and reaps the running child, if any

impl PluginLoaderLoadedPlugin {
	/// Kills and reaps the running child, if any.
	///
	/// `Hosted::Process::Child::Terminate` releases the owned lease, which closes
	/// the Windows Job Object (killing every process still in it) or terminates
	/// the Unix process group, then kills the direct child; `Wait` reaps it. No
	/// separate Air sandbox guard remains.
	pub async fn Stop(&self) -> Result<()> {
		let mut Guard = self.child.lock().await;

		if let Some(mut Child) = Guard.take() {
			Child.Terminate();

			let _ = Child.Wait().await;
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

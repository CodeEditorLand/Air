//! # LibraryAir::Plugins::Runtime::PluginLoader::PluginLoader::DiscoverAll: call `DiscoverInPath` for each configured path and collect the results; a failing path is logged and skipped

impl PluginLoaderPluginLoader {
	/// Call `DiscoverInPath` for each configured path and collect the
	/// results; a failing path is logged and skipped.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn DiscoverAll(&self) -> Result<Vec<PluginDiscoveryResult>> {
		let mut results = vec![];

		for path in &self.PluginPaths {
			match self.DiscoverInPath(path).await {
				Ok(mut discovered) => {
					results.append(&mut discovered);
				},

				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginLoader] Failed to discover plugins in \
						 {}: {}",
						path,
						e
					);
				},
			}
		}

		Ok(results)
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
			PluginLoader::PluginLoader::PluginLoaderPluginLoader,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};

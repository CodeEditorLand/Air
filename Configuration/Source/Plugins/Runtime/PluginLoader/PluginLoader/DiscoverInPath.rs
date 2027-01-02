//! # LibraryAir::Plugins::Runtime::PluginLoader::PluginLoader::DiscoverInPath: scan `path` for plugin directories carrying a `plugin.json` manifest

impl PluginLoaderPluginLoader {
	/// Scan `path` for plugin directories carrying a `plugin.json` manifest.
	///
	/// A missing directory yields an empty list; an unreadable or invalid
	/// manifest is skipped with a warning; an unreadable directory is an
	/// `AirError::FileSystem` error.
	pub async fn DiscoverInPath(
		&self,

		path: &str,
	) -> Result<Vec<PluginDiscoveryResult>> {
		dev_log!(
			"extensions",
			"[PluginLoader] Discovering plugins in: {}",
			path
		);

		// Use the shared expansion so `~/` and `~\` resolve against the
		// platform home directory (`dirs::home_dir()`, which is `$HOME` on
		// Unix and `%USERPROFILE%` on Windows) instead of reading `HOME`
		// directly. A `~name` form is not a home-relative path and stays
		// literal, as before.
		let Expanded = if path.is_empty() {
			PathBuf::from(path)
		} else if path == "~"
			|| path.starts_with("~/")
			|| path.starts_with("~\\")
		{
			crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
				path,
			)?
		} else {
			PathBuf::from(path)
		};

		if !Expanded.exists() {
			return Ok(Vec::new());
		}

		let mut Results: Vec<PluginDiscoveryResult> = Vec::new();

		let mut Entries =
			tokio::fs::read_dir(&Expanded).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read plugin directory {}: {}",
					Expanded.display(),
					e
				))
			})?;

		while let Some(Entry) = Entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read plugin directory entry in {}: {}",
				Expanded.display(),
				e
			))
		})? {
			let Dir = Entry.path();

			if !Dir.is_dir() {
				continue;
			}

			let ManifestPath = Dir.join("plugin.json");

			let Ok(Text) = tokio::fs::read_to_string(&ManifestPath).await
			else {
				continue;
			};

			let Manifest = match serde_json::from_str::<PluginManifest>(&Text) {
				Ok(Manifest) => Manifest,

				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginLoader] invalid manifest {}: {}",
						ManifestPath.display(),
						e
					);

					continue;
				},
			};

			let plugin_id = Manifest.plugin.id.clone();

			Results.push(PluginDiscoveryResult {
				enabled: true,

				ManifestPath: ManifestPath.to_string_lossy().to_string(),

				metadata: Manifest.plugin,

				plugin_id,
			});
		}

		// `read_dir` yields entries in filesystem order; sort so discovery
		// output is stable across filesystems and operating systems.
		Results.sort_by(|A, B| A.ManifestPath.cmp(&B.ManifestPath));

		Ok(Results)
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

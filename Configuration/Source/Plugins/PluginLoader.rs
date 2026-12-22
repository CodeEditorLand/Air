//! # LibraryAir::Plugins::PluginLoader: plugin discovery and loading
//!
//! ## Contract
//!
//! - `PluginLoader { PluginPaths }`: discovery paths, defaulting to
//!   `/usr/local/lib/Air/plugins` and `~/.local/share/Air/plugins`;
//!   `AddPath(<Path>)` appends one.
//! - `DiscoverAll(&self) -> Result<Vec<PluginDiscoveryResult>>`: calls
//!   `DiscoverInPath` for each path, logs a warning on tag `extensions` when
//!   one fails, and returns the collected results.
//! - `DiscoverInPath(&self, <Path>) -> Result<Vec<PluginDiscoveryResult>>`:
//!   expands a leading `~` through `ConfigurationManager::ExpandPath` (the
//!   platform home directory, accepting both `/` and `\` after `~`), scans
//!   each subdirectory for a `plugin.json` manifest, parses it as
//!   `PluginManifest` and returns one result per manifest with `plugin_id` =
//!   `metadata.id`, `enabled: true`, in manifest-path order; a missing
//!   directory yields an empty list, an unreadable or invalid manifest is
//!   skipped, and an unreadable directory is an `AirError::FileSystem` error.
//! - `LoadFromDiscovery(&self, <Discovery>) -> Result<Arc<Box<dyn Plugin>>>`:
//!   reads `<Discovery>.ManifestPath`, parses the manifest, refuses a manifest
//!   whose `plugin.id` differs from `<Discovery>.plugin_id`, refuses an empty
//!   `main` or a `main` that does not exist beside the manifest, and returns a
//!   `LoadedPlugin` carrying the manifest metadata and sandbox configuration
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A loaded plugin runs only the trait defaults: lifecycle hooks are no-ops
//!   and inter-plugin messages are refused; the `main` entry point is checked
//!   for existence but not executed.
//! - A plugin is a directory with a `plugin.json` manifest; loose files and
//!   manifests with another name are not discovered.

use std::{path::PathBuf, sync::Arc};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Plugin::Trait as Plugin,
		PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		PluginHooks::Trait as PluginHooks,
		PluginManifest::Struct as PluginManifest,
		PluginMetadata::Struct as PluginMetadata,
		PluginSandboxConfig::PluginSandboxConfig,
	},
	Result,
	dev_log,
};

/// Plugin loaded from its manifest: manifest metadata, optional sandbox
/// configuration and declared capabilities; behaviour is the trait defaults.
struct LoadedPlugin {

	metadata:PluginMetadata,

	sandbox:Option<PluginSandboxConfig>,
}

#[async_trait]
impl PluginHooks for LoadedPlugin {}

#[async_trait]
impl Plugin for LoadedPlugin {

	fn metadata(&self) -> &PluginMetadata { &self.metadata }

	fn SandboxConfig(&self) -> PluginSandboxConfig {
		self.sandbox.clone().unwrap_or_default()
	}

	fn HasCapability(&self, capability:&str) -> bool {
		self.metadata.capabilities.iter().any(|Each| Each == capability)
	}
}

/// Plugin loader for discovering and loading plugins.
pub struct PluginLoader {

	/// Directories searched by `DiscoverAll`, in order.
	PluginPaths:Vec<String>,
}

impl PluginLoader {

	/// Create a loader with `/usr/local/lib/Air/plugins` and
	/// `~/.local/share/Air/plugins` as discovery paths.
	pub fn new() -> Self {
		Self {
			PluginPaths:vec![
				"/usr/local/lib/Air/plugins".to_string(),

				"~/.local/share/Air/plugins".to_string(),
			],
		}
	}

	/// Append `path` to the discovery paths.
	pub fn AddPath(&mut self, path:String) { self.PluginPaths.push(path); }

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

	/// Scan `path` for plugin directories carrying a `plugin.json` manifest.
	///
	/// A missing directory yields an empty list; an unreadable or invalid
	/// manifest is skipped with a warning; an unreadable directory is an
	/// `AirError::FileSystem` error.
	pub async fn DiscoverInPath(
		&self,

		path:&str,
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
			crate::Configuration::ConfigurationManager::Struct::ExpandPath(path)?
		} else {
			PathBuf::from(path)
		};

		if !Expanded.exists() {
			return Ok(Vec::new());
		}

		let mut Results:Vec<PluginDiscoveryResult> = Vec::new();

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
				enabled:true,

				ManifestPath:ManifestPath.to_string_lossy().to_string(),

				metadata:Manifest.plugin,

				plugin_id,
			});
		}

		// `read_dir` yields entries in filesystem order; sort so discovery
		// output is stable across filesystems and operating systems.
		Results.sort_by(|A, B| A.ManifestPath.cmp(&B.ManifestPath));

		Ok(Results)
	}

	/// Load the plugin described by `discovery`: read and parse its manifest,
	/// check the id and entry point, and return a `LoadedPlugin`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when the manifest cannot be read or parsed,
	/// names another id, declares an empty `main`, or the `main` entry does
	/// not exist beside the manifest.
	pub async fn LoadFromDiscovery(
		&self,

		discovery:&PluginDiscoveryResult,
	) -> Result<Arc<Box<dyn Plugin>>> {
		let ManifestPath = PathBuf::from(&discovery.ManifestPath);

		let Text = std::fs::read_to_string(&ManifestPath).map_err(|e| {
			AirError::Plugin(format!(
				"cannot read manifest {}: {}",

				ManifestPath.display(),

				e
			))
		})?;

		let Manifest =
			serde_json::from_str::<PluginManifest>(&Text).map_err(|e| {
				AirError::Plugin(format!(
					"invalid manifest {}: {}",

					ManifestPath.display(),

					e
				))
			})?;

		if Manifest.plugin.id != discovery.plugin_id {
			return Err(AirError::Plugin(format!(
				"manifest id '{}' does not match discovery id '{}'",

				Manifest.plugin.id, discovery.plugin_id
			)));
		}

		if Manifest.main.is_empty() {
			return Err(AirError::Plugin(format!(
				"plugin '{}' declares an empty main entry",

				discovery.plugin_id
			)));
		}

		let MainPath = ManifestPath
			.parent()
			.unwrap_or_else(|| std::path::Path::new("."))
			.join(&Manifest.main);

		if !MainPath.exists() {
			return Err(AirError::Plugin(format!(
				"plugin '{}' entry {} does not exist",

				discovery.plugin_id,

				MainPath.display()
			)));
		}

		dev_log!("extensions", "Loaded plugin '{}'", discovery.plugin_id);

		Ok(Arc::new({
			let Eliminated:Box<dyn Plugin> = Box::new(LoadedPlugin {
				metadata:Manifest.plugin,

				sandbox:Manifest.sandbox,
			});

			Eliminated
		}))
	}
}

impl Default for PluginLoader {

	fn default() -> Self { Self::new() }
}

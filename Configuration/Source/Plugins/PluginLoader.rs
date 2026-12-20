//! # Air::Plugins::PluginLoader: plugin discovery and loading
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
//!   expands a leading `~` to `$HOME`, scans each subdirectory for a
//!   `plugin.json` manifest, parses it as `PluginManifest` and returns one
//!   result per manifest with `plugin_id` = `metadata.id`, `enabled: true`; a
//!   missing directory yields an empty list, an unreadable or invalid manifest
//!   is skipped, and an unreadable directory is an `AirError::FileSystem`
//!   error.
//! - `LoadFromDiscovery(&self, <Discovery>) -> Result<Arc<Box<dyn Plugin>>>`:
//!   refuses every discovery result with `AirError::Plugin` naming
//!   `<Discovery>.plugin_id` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Loading is a stub: `LoadFromDiscovery` always returns `Err`.
//! - A plugin is a directory with a `plugin.json` manifest; loose files and
//!   manifests with another name are not discovered.

use std::{path::PathBuf, sync::Arc};

use crate::{
	AirError,
	Plugins::{
		Plugin::Trait as Plugin,
		PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		PluginManifest::Struct as PluginManifest,
	},
	Result,
	dev_log,
};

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

		let Expanded = match path.strip_prefix("~/") {
			Some(Rest) => {
				match std::env::var("HOME") {
					Ok(Home) => PathBuf::from(Home).join(Rest),

					Err(_) => PathBuf::from(path),
				}
			},

			None => PathBuf::from(path),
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

		Ok(Results)
	}

	/// Refuse `discovery` with `AirError::Plugin` naming its `plugin_id`;
	/// loading is not implemented.
	///
	/// # Errors
	///
	/// Always returns `AirError::Plugin`.
	pub async fn LoadFromDiscovery(
		&self,

		discovery:&PluginDiscoveryResult,
	) -> Result<Arc<Box<dyn Plugin>>> {
		// Stub: no plugin is loaded; every discovery result is refused.
		Err(AirError::Plugin(format!(
			"Plugin loading not yet implemented: {}",
			discovery.plugin_id
		)))
	}
}

impl Default for PluginLoader {
	fn default() -> Self { Self::new() }
}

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
//!   logs the path and returns an empty list.
//! - `LoadFromDiscovery(&self, <Discovery>) -> Result<Arc<Box<dyn Plugin>>>`:
//!   refuses every discovery result with `AirError::Plugin` naming
//!   `<Discovery>.plugin_id` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Discovery is a stub: `DiscoverInPath` never scans the directory and always
//!   returns an empty list, so `DiscoverAll` returns an empty list and never
//!   `Err`.
//! - Loading is a stub: `LoadFromDiscovery` always returns `Err`.
//! - `~` in a configured path is not expanded to the home directory.

use std::sync::Arc;

use crate::{
	AirError,
	Plugins::{
		Plugin::Trait as Plugin,
		PluginDiscoveryResult::Struct as PluginDiscoveryResult,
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

	/// Log `path` and return an empty list; no directory is scanned.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn DiscoverInPath(
		&self,

		path:&str,
	) -> Result<Vec<PluginDiscoveryResult>> {
		let Results = vec![];

		// Stub: the directory is not scanned; the list is always empty.
		dev_log!(
			"extensions",
			"[PluginLoader] Discovering plugins in: {}",
			path
		);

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

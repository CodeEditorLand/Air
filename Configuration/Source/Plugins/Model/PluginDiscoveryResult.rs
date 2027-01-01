//! # LibraryAir::Plugins::Model::PluginDiscoveryResult: one discovered plugin
//!
//! ## Contract
//!
//! - `Struct { plugin_id, ManifestPath, metadata, enabled }`: serializable
//!   result of plugin discovery, with field names as serde keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `PluginLoader` owns discovery and
//!   `PluginManager` owns state transitions.
//! - No validation: an empty id or manifest path is accepted as written.

/// Plugin discovery result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPluginDiscoveryResult {
	/// Discovered plugin id.
	pub plugin_id: String,

	/// Path to the plugin's manifest file.
	pub ManifestPath: String,

	/// Metadata read from the manifest.
	pub metadata: PluginMetadata,

	/// Whether the plugin is enabled.
	pub enabled: bool,
}

use serde::{Deserialize, Serialize};

use crate::Plugins::Contract::PluginMetadata::ContractPluginMetadata as PluginMetadata;

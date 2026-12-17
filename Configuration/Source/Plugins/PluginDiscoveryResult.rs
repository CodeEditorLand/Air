//! # Air::Plugins::PluginDiscoveryResult: one discovered plugin
//!
//! ## What this is
//!
//! The serializable result of plugin discovery: plugin id, manifest path,
//! metadata and enabled flag.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; discovery owns
//!   finding plugins.

use serde::{Deserialize, Serialize};

use crate::Plugins::PluginMetadata::Struct as PluginMetadata;

/// Plugin discovery result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub plugin_id:String,

	pub ManifestPath:String,

	pub metadata:PluginMetadata,

	pub enabled:bool,
}

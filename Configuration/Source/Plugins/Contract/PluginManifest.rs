//! # LibraryAir::Plugins::Contract::PluginManifest: a plugin manifest
//!
//! ## Contract
//!
//! - `Struct { plugin, main, sandbox }`: serializable manifest with plugin
//!   metadata, main entry point and optional sandbox configuration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the plugin host owns manifest
//!   validation.
//! - No validation: an empty `main` is accepted as written.

use serde::{Deserialize, Serialize};

use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;

/// Plugin manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Plugin metadata.
	pub plugin:PluginMetadata,

	/// Main entry point of the plugin.
	pub main:String,

	/// Optional sandbox configuration; `None` leaves the default.
	pub sandbox:Option<PluginSandboxConfig>,
}

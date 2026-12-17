//! # Air::Plugins::PluginManifest: a plugin manifest
//!
//! ## What this is
//!
//! The serializable plugin manifest: metadata, main entry point and optional
//! sandbox configuration.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the plugin host
//!   owns manifest validation.

use serde::{Deserialize, Serialize};

use crate::Plugins::{
	PluginMetadata::Struct as PluginMetadata,
	PluginSandboxConfig::PluginSandboxConfig,
};

/// Plugin manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub plugin:PluginMetadata,

	pub main:String,

	pub sandbox:Option<PluginSandboxConfig>,
}

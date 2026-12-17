//! # Air::Plugins::PluginCapability: a plugin's declared capability
//!
//! ## What this is
//!
//! The serializable capability and permission descriptor of a plugin: name,
//! description and required permissions.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the plugin host
//!   owns permission enforcement.

use serde::{Deserialize, Serialize};

/// Plugin capability and permission descriptor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub description:String,

	pub RequiredPermissions:Vec<String>,
}

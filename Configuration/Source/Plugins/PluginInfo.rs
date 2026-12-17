//! # Air::Plugins::PluginInfo: a listed plugin
//!
//! ## What this is
//!
//! The serializable listing entry for a plugin: id, metadata, state, uptime
//! and optional error.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the plugin host
//!   owns state transitions.

use serde::{Deserialize, Serialize};

use crate::Plugins::{
	PluginMetadata::Struct as PluginMetadata,
	PluginState::Enum as PluginState,
};

/// Plugin information for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub id:String,

	pub metadata:PluginMetadata,

	pub state:PluginState,

	pub UptimeSecs:u64,

	pub error:Option<String>,
}

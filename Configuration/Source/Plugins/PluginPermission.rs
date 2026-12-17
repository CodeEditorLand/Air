//! # Air::Plugins::PluginPermission: plugin permission variants
//!
//! ## What this is
//!
//! The serializable permission enum: `Filesystem`, `Network`, `System`,
//! `InterPlugin` and `Custom`, each carrying its scoped flags and allowlists.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable enum; the plugin host owns
//!   enforcement.

use serde::{Deserialize, Serialize};

/// Plugin permission
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Access filesystem
	Filesystem { read:bool, write:bool, paths:Vec<String> },

	/// Access network
	Network { outbound:bool, inbound:bool, hosts:Vec<String> },

	/// Access system resources
	System { cpu:bool, memory:bool },

	/// Access other plugins
	InterPlugin { plugins:Vec<String>, actions:Vec<String> },

	/// Custom permission
	Custom(String),
}

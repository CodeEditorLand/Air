//! # Air::Plugins::PluginDependency: a plugin dependency
//!
//! ## What this is
//!
//! The serializable dependency specification of a plugin: plugin id (wire key
//! `PluginId`), minimum and optional maximum version, and the optional flag.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the resolver
//!   owns version checks.

use serde::{Deserialize, Serialize};

/// Plugin dependency specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	#[serde(rename = "PluginId")]
	pub PluginID:String,

	pub MinVersion:String,

	pub MaxVersion:Option<String>,

	pub optional:bool,
}

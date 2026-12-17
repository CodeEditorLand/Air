//! # Air::Plugins::PluginMetadata: a plugin's identity and requirements
//!
//! ## What this is
//!
//! The serializable plugin metadata: id, name, version, description, author,
//! min/max Air version compatibility, dependencies and capabilities.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the plugin host
//!   owns compatibility checks.

use serde::{Deserialize, Serialize};

use crate::Plugins::PluginDependency::Struct as PluginDependency;

/// Plugin metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub id:String,

	pub name:String,

	pub version:String,

	pub description:String,

	pub author:String,

	pub MinAirVersion:String,

	pub MaxAirVersion:Option<String>,

	pub dependencies:Vec<PluginDependency>,

	pub capabilities:Vec<String>,
}

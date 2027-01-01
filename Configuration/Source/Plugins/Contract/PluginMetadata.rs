//! # LibraryAir::Plugins::Contract::PluginMetadata: a plugin's identity and requirements
//!
//! ## Contract
//!
//! - `Struct { id, name, version, description, author, MinAirVersion,
//!   MaxAirVersion, dependencies, capabilities }`: serializable plugin metadata
//!   with field names as serde keys; `capabilities` holds names as strings.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `PluginManager` owns
//!   compatibility and dependency checks.
//! - No validation: empty required fields are accepted as written.

/// Plugin metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractPluginMetadata {
	/// Unique plugin id; alphanumeric, `-` and `_`, at most 100 bytes.
	pub id: String,

	/// Display name.
	pub name: String,

	/// Plugin version string.
	pub version: String,

	/// Human-readable description.
	pub description: String,

	/// Author name.
	pub author: String,

	/// Minimum Air version required.
	pub MinAirVersion: String,

	/// Optional maximum Air version supported.
	pub MaxAirVersion: Option<String>,

	/// Required and optional plugin dependencies.
	pub dependencies: Vec<PluginDependency>,

	/// Capability names declared by the plugin.
	pub capabilities: Vec<String>,
}

use serde::{Deserialize, Serialize};

use crate::Plugins::Contract::PluginDependency::ContractPluginDependency as PluginDependency;

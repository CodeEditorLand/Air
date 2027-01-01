//! # LibraryAir::Plugins::Contract::PluginCapability: a plugin's declared capability
//!
//! ## Contract
//!
//! - `Struct { name, description, RequiredPermissions }`: serializable
//!   capability descriptor; `RequiredPermissions` holds permission names as
//!   strings, not `PluginPermission` values.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the plugin host owns permission
//!   enforcement.
//! - No validation: a capability with an empty name or unknown permission
//!   string is accepted as written.

/// Plugin capability and permission descriptor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractPluginCapability {
	/// Capability name.
	pub name: String,

	/// Human-readable capability description.
	pub description: String,

	/// Permission names required by the capability.
	pub RequiredPermissions: Vec<String>,
}

use serde::{Deserialize, Serialize};

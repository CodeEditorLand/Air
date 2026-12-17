//! # Air::Updates::PlatformMetadata: platform-specific update metadata
//!
//! ## What this is
//!
//! The serializable platform-specific update metadata: package format,
//! installation instructions, required disk space, admin-privilege flag and
//! additional parameters.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the updater
//!   owns applying the package.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Platform-specific update metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Package format (exe, dmg, appimage, etc.)
	pub package_format:String,

	/// Installation instructions
	pub install_instructions:Vec<String>,

	/// Required disk space in bytes
	pub required_disk_space:u64,

	/// Whether admin privileges are required
	pub requires_admin:bool,

	/// Additional platform-specific parameters
	pub additional_params:HashMap<String, serde_json::Value>,
}

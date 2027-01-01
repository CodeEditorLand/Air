//! # LibraryAir::Updates::Contract::PlatformMetadata: platform-specific update metadata
//!
//! ## Contract
//!
//! - `ContractPlatformMetadata`: serializable metadata carrying
//!   `package_format`, `install_instructions`, `required_disk_space`,
//!   `requires_admin` and `additional_params`.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct only; `UpdateManager` owns
//!   applying the package and checking disk space.

/// Platform-specific update metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractPlatformMetadata {
	/// Package format (exe, dmg, appimage, etc.).
	pub package_format: String,

	/// Installation instructions.
	pub install_instructions: Vec<String>,

	/// Required disk space in bytes.
	pub required_disk_space: u64,

	/// Whether admin privileges are required.
	pub requires_admin: bool,

	/// Additional platform-specific parameters.
	pub additional_params: BBTreeMap<String, serde_json::Value>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

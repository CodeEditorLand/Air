//! # LibraryAir::Plugins::Model::PluginValidationResult: plugin validation outcome
//!
//! ## Contract
//!
//! - `Enum { Valid, Invalid(String), Warning(String) }`: serializable
//!   validation outcome; `Invalid` and `Warning` carry a message.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the validator owns the checks
//!   that produce it.
//! - No `Display` or error conversion; callers match the variant.

/// Plugin validation outcome.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModelPluginValidationResult {

	/// Plugin passed validation.
	Valid,

	/// Plugin failed validation with a reason.
	Invalid(String),

	/// Plugin passed with a warning.
	Warning(String),
}

use serde::{Deserialize, Serialize};

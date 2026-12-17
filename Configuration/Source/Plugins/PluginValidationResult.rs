//! # Air::Plugins::PluginValidationResult: plugin validation outcome
//!
//! ## What this is
//!
//! The serializable validation result of a plugin: `Valid`, `Invalid(String)`
//! or `Warning(String)`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is the result enum; the validator owns the
//!   checks that produce it.

use serde::{Deserialize, Serialize};

/// Plugin validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Enum {
	Valid,

	Invalid(String),

	Warning(String),
}

//! # crate::CLI::CommandTypes::ValidationResult: Result of argument validation for a parsed command.
//!
//! ## What this is
//!
//! Result of argument validation for a parsed command.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

/// Result of argument validation for a parsed command.
#[derive(Debug, Clone)]
pub enum ValidationResult {
	Valid,

	Invalid(String),
}

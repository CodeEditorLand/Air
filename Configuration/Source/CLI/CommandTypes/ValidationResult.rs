//! # CLI::CommandTypes::ValidationResult: parsed-command validation outcome
//!
//! ## Contract
//!
//! - `Enum { Valid, Invalid(String) }`: whether a parsed command is valid, with
//!   the reason when it is not.
//!
//! ## Limits
//!
//! - Carries no validation logic; the parser and handler produce the outcome.

/// Result of argument validation for a parsed command.
#[derive(Debug, Clone)]
pub enum CommandTypesValidationResult {

	/// Arguments are valid.
	Valid,

	/// Arguments are invalid with the given reason.
	Invalid(String),
}

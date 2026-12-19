//! # CLI::CommandTypes::DiagnosticLevel: verbosity for diagnostics
//!
//! ## Contract
//!
//! - `Enum { Basic, Extended, Full }`: the closed set of diagnostic verbosity
//!   levels, ordered from least to most detail.
//!
//! ## Limits
//!
//! - Carries no parsing or ordering logic; `CLIParser` maps flags to variants.

/// Verbosity level for diagnostic operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Basic diagnostics.
	Basic,

	/// Extended diagnostics.
	Extended,

	/// Full diagnostics.
	Full,
}

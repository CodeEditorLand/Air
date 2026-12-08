//! # crate::CLI::CommandTypes::DiagnosticLevel: Verbosity level for diagnostic operations.
//!
//! ## What this is
//!
//! Verbosity level for diagnostic operations.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

/// Verbosity level for diagnostic operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticLevel {
	Basic,

	Extended,

	Full,
}

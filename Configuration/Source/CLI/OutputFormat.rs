//! # Air::CLI::OutputFormat: CLI output rendering format
//!
//! ## What this is
//!
//! The enum of CLI output formats: `Plain`, `Table` or `JSON`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the CLI owns rendering each
//!   format.

/// Output format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	Plain,

	Table,

	JSON,
}

//! # CLI::OutputFormat: CLI output rendering format
//!
//! ## Contract
//!
//! - `Enum { Plain, Table, JSON }`: the closed set of CLI output formats.
//!
//! ## Limits
//!
//! - Nothing at this level: it is a plain enum; the CLI owns rendering each
//!   format.

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CLIOutputFormat {

	/// Unformatted plain text.
	Plain,

	/// Aligned table output.
	Table,

	/// JSON output.
	JSON,
}

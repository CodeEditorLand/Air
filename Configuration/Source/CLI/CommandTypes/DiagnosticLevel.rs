//! # CLI::CommandTypes::DiagnosticLevel: verbosity for diagnostics
//!
//! ## Contract
//!
//! - `Enum { Basic, Extended, Full }`: the closed set of diagnostic verbosity
//!   levels, ordered from least to most detail.
//! - `MUST` write out every value spelling with `#[value(name = "...")]`
//!   (mechanism: explicit attributes; no `rename_all`).
//!
//! ## Limits
//!
//! - Carries no ordering logic; clap maps `--Level` to a variant.
//!
//! Because: the level is a closed value set on the `Debug` verb, so clap
//! parses and documents it from this enum.

/// Verbosity level for diagnostic operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CommandTypesDiagnosticLevel {

	/// Basic diagnostics.
	#[value(name = "Basic")]
	Basic,

	/// Extended diagnostics.
	#[value(name = "Extended")]
	Extended,

	/// Full diagnostics.
	#[value(name = "Full")]
	Full,
}

use clap::ValueEnum;

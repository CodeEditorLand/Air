//! # CLI::Verb::DebugOperation: the closed set of debug operations
//!
//! ## Contract
//!
//! - `VerbDebugOperation`: `DumpState`, `DumpConnections`, `HealthCheck` and `Diagnostics`,
//!   one variant per `Debug` operation.
//! - `MUST` write out every value spelling with `#[value(name = "...")]`
//!   (mechanism: explicit attributes; no `rename_all`).
//! - Refuses a lowercase or unknown operation when clap parses the command line
//!   (mechanism: clap `ValueEnum`).
//!
//! ## Limits
//!
//! - Carries no behaviour; `CLI::Run::Fn` maps the operation and its flags to a
//!   `DebugCommand::CommandTypesDebugCommand`.
//!
//! Because: the operation is positional and closed, so a free-form string can
//! never reach the handler.

/// One `Debug` operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum VerbDebugOperation {

	/// Dump daemon or service state
	#[value(name = "DumpState")]
	DumpState,

	/// Dump active connections
	#[value(name = "DumpConnections")]
	DumpConnections,

	/// Run a health check
	#[value(name = "HealthCheck")]
	HealthCheck,

	/// Run diagnostics at the given level
	#[value(name = "Diagnostics")]
	Diagnostics,
}

use clap::ValueEnum;

//! # CLI::CommandTypes::DebugCommand: debug and diagnostic sub-commands
//!
//! ## Contract
//!
//! - `Enum { DumpState, DumpConnections, HealthCheck, Diagnostics }`: the debug
//!   sub-commands with their inline service, json, format, verbose and
//!   `DiagnosticLevel` fields.
//!
//! ## Limits
//!
//! - Carries no parsing or execution logic: `CLI::Run::Fn` builds it and
//!   `Binary::HandleCommand` dispatches it.

/// Debug and diagnostic sub-commands.
#[derive(Debug, Clone)]
pub enum CommandTypesDebugCommand {
	/// Dump daemon or service state.
	DumpState {
		/// Optional service name to dump.
		service: Option<String>,

		/// Emit JSON output.
		json: bool,
	},

	/// Dump active connections.
	DumpConnections {
		/// Optional output format name.
		format: Option<String>,
	},

	/// Run a health check.
	HealthCheck {
		/// Include verbose detail.
		verbose: bool,

		/// Optional service name to check.
		service: Option<String>,
	},

	/// Run diagnostics at the given level.
	Diagnostics {
		/// Verbosity level for the diagnostics.
		level: DiagnosticLevel,
	},
}

use crate::CLI::CommandTypes::DiagnosticLevel::CommandTypesDiagnosticLevel as DiagnosticLevel;

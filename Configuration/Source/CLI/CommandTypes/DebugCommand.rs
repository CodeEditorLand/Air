//! # crate::CLI::CommandTypes::Enum: Debug and diagnostic sub-commands.
//!
//! ## What this is
//!
//! Debug and diagnostic sub-commands.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use crate::CLI::CommandTypes::DiagnosticLevel::Enum as DiagnosticLevel;

/// Debug and diagnostic sub-commands.
#[derive(Debug, Clone)]
pub enum Enum {
	DumpState { service:Option<String>, json:bool },

	DumpConnections { format:Option<String> },

	HealthCheck { verbose:bool, service:Option<String> },

	Diagnostics { level:DiagnosticLevel },
}

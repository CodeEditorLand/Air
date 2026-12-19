//! # CLI::CommandTypes::Command: top-level CLI command
//!
//! ## Contract
//!
//! - `Enum`: the top-level CLI commands `Status`, `Restart`, `Config`,
//!   `Metrics`, `Logs`, `Debug`, `Help` and `Version`, with inline fields for
//!   their flags and optional service names.
//! - `MUST` route config and debug details through `ConfigCommand::Enum` and
//!   `DebugCommand::Enum` rather than flattening their flags here.
//!
//! ## Limits
//!
//! - Carries no parsing or validation logic: `CLIParser` constructs it and
//!   `CLIHandler` interprets it.

use crate::CLI::CommandTypes::{
	ConfigCommand::Enum as ConfigCommand,
	DebugCommand::Enum as DebugCommand,
};

/// Top-level CLI command.
#[derive(Debug, Clone)]
pub enum Enum {
	/// Query daemon or service status.
	Status {
		/// Optional service name to filter by.
		service:Option<String>,

		/// Include verbose detail.
		verbose:bool,

		/// Emit JSON output.
		json:bool,
	},

	/// Restart a service or the whole daemon.
	Restart {
		/// Optional service name to restart.
		service:Option<String>,

		/// Force the restart.
		force:bool,
	},

	/// Run a configuration sub-command.
	Config(ConfigCommand),

	/// Query daemon metrics.
	Metrics {
		/// Emit JSON output.
		json:bool,

		/// Optional service name to filter by.
		service:Option<String>,
	},

	/// Query daemon logs.
	Logs {
		/// Optional service name to filter by.
		service:Option<String>,

		/// Optional number of trailing lines.
		tail:Option<usize>,

		/// Optional log filter pattern.
		filter:Option<String>,

		/// Follow the log stream.
		follow:bool,
	},

	/// Run a debug sub-command.
	Debug(DebugCommand),

	/// Show help, optionally for one command.
	Help {
		/// Optional command name to describe.
		command:Option<String>,
	},

	/// Show the daemon version.
	Version,
}

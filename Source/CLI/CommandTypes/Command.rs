//! # crate::CLI::CommandTypes::Enum: Top-level CLI command.
//!
//! ## What this is
//!
//! Top-level CLI command.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use crate::CLI::CommandTypes::{
	ConfigCommand::Enum as ConfigCommand,
	DebugCommand::Enum as DebugCommand,
};

/// Top-level CLI command.
#[derive(Debug, Clone)]
pub enum Enum {
	Status {
		service:Option<String>,

		verbose:bool,

		json:bool,
	},

	Restart {
		service:Option<String>,

		force:bool,
	},

	Config(ConfigCommand),

	Metrics {
		json:bool,

		service:Option<String>,
	},

	Logs {
		service:Option<String>,

		tail:Option<usize>,

		filter:Option<String>,

		follow:bool,
	},

	Debug(DebugCommand),

	Help {
		command:Option<String>,
	},

	Version,
}

//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<Outcome::Enum, String>`: map each parsed
//!   verb to the `CLI::CommandTypes::Command` the handler executes, or to the
//!   daemon start options; `None` maps to `Daemon` with no config and no bind.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a `Config` operation without the flags it needs: `Get` needs
//!   `--Key`, `Set` needs `--Key` and `--Value` (mechanism: `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not execute a command or start the daemon; `Binary::RunDaemon` and
//!   `Binary::HandleCommand` own those.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Config_Command` and `Debug_Command` are private
//! helpers used by `Fn` alone.

use std::path::PathBuf;

use crate::CLI::{
	CommandTypes::{
		Command::Enum as Command,
		ConfigCommand::Enum as ConfigCommand,
		DebugCommand::Enum as DebugCommand,
		DiagnosticLevel::Enum as DiagnosticLevel,
	},
	Verb::{
		ConfigOperation::Enum as ConfigOperation,
		DebugOperation::Enum as DebugOperation,
		Enum,
	},
};

pub mod Outcome;

/// Map one `Config` operation and its flags to a `ConfigCommand`.
fn Config_Command(
	Operation:ConfigOperation,

	Key:Option<String>,

	Value:Option<String>,

	Validate:bool,

	JSON:bool,

	Path:Option<PathBuf>,
) -> Result<ConfigCommand, String> {
	match Operation {
		ConfigOperation::Get => {
			let Key = Key
				.ok_or_else(|| String::from("Config Get needs --Key <key>"))?;

			Ok(ConfigCommand::Get { key:Key })
		},

		ConfigOperation::Set => {
			let Key = Key
				.ok_or_else(|| String::from("Config Set needs --Key <key>"))?;

			let Value = Value.ok_or_else(|| {
				String::from("Config Set needs --Value <value>")
			})?;

			Ok(ConfigCommand::Set { key:Key, value:Value })
		},

		ConfigOperation::Reload => {
			Ok(ConfigCommand::Reload { validate:Validate })
		},

		ConfigOperation::Show => Ok(ConfigCommand::Show { json:JSON }),

		ConfigOperation::Validate => {
			Ok(ConfigCommand::Validate {
				path:Path.map(|Each| Each.display().to_string()),
			})
		},
	}
}

/// Map one `Debug` operation and its flags to a `DebugCommand`.
fn Debug_Command(
	Operation:DebugOperation,

	Service:Option<String>,

	JSON:bool,

	Format:Option<String>,

	Verbose:bool,

	Level:DiagnosticLevel,
) -> DebugCommand {
	match Operation {
		DebugOperation::DumpState => {
			DebugCommand::DumpState { service:Service, json:JSON }
		},

		DebugOperation::DumpConnections => {
			DebugCommand::DumpConnections { format:Format }
		},

		DebugOperation::HealthCheck => {
			DebugCommand::HealthCheck { verbose:Verbose, service:Service }
		},

		DebugOperation::Diagnostics => {
			DebugCommand::Diagnostics { level:Level }
		},
	}
}

/// Map one parsed verb to the action the binary performs.
///
/// # Errors
///
/// Returns a message when a `Config` operation is missing a required flag.
pub fn Fn(Verb:Option<Enum>) -> Result<Outcome::Enum, String> {
	match Verb {
		None => Ok(Outcome::Enum::Daemon { Config:None, Bind:None }),

		Some(Enum::Start { Config, Bind }) => {
			Ok(Outcome::Enum::Daemon {
				Config:Config.map(|Each| Each.display().to_string()),

				Bind,
			})
		},

		Some(Enum::Status { Service, Verbose, JSON }) => {
			Ok(Outcome::Enum::Command(Command::Status {
				service:Service,

				verbose:Verbose,

				json:JSON,
			}))
		},

		Some(Enum::Restart { Service, Force }) => {
			Ok(Outcome::Enum::Command(Command::Restart {
				service:Service,

				force:Force,
			}))
		},

		Some(Enum::Config { Operation, Key, Value, Validate, JSON, Path }) => {
			Config_Command(Operation, Key, Value, Validate, JSON, Path)
				.map(|Each| Outcome::Enum::Command(Command::Config(Each)))
		},

		Some(Enum::Metrics { JSON, Service }) => {
			Ok(Outcome::Enum::Command(Command::Metrics {
				json:JSON,

				service:Service,
			}))
		},

		Some(Enum::Logs { Service, Tail, Filter, Follow }) => {
			Ok(Outcome::Enum::Command(Command::Logs {
				service:Service,

				tail:Tail,

				filter:Filter,

				follow:Follow,
			}))
		},

		Some(Enum::Debug {
			Operation,
			Service,
			JSON,
			Format,
			Verbose,
			Level,
		}) => {
			Ok(Outcome::Enum::Command(Command::Debug(Debug_Command(
				Operation, Service, JSON, Format, Verbose, Level,
			))))
		},
	}
}

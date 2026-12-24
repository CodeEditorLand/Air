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


use crate::CLI::CommandTypes::Command::Enum as Command;
use crate::CLI::Verb::Enum;

#[path = "Run/Outcome.rs"]
pub mod Outcome;

#[path = "Run/ConfigCommand.rs"]
pub mod ConfigCommand;

#[path = "Run/DebugCommand.rs"]
pub mod DebugCommand;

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
			ConfigCommand::Fn(Operation, Key, Value, Validate, JSON, Path)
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
			Ok(Outcome::Enum::Command(Command::Debug(DebugCommand::Fn(
				Operation, Service, JSON, Format, Verbose, Level,
			))))
		},
	}
}

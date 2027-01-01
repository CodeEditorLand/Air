//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<Outcome::RunOutcomeEnum, String>`: map
//!   each parsed verb to the `CLI::CommandTypes::Command` the handler executes,
//!   or to the daemon start options; `None` maps to `Daemon` with no config and
//!   no bind.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm
//!   (mechanism: exhaustive `match`).
//! - Refuses a `Config` operation without the flags it needs: `Get` needs
//!   `--Key`, `Set` needs `--Key` and `--Value` (mechanism: `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not execute a command or start the daemon; `Binary::RunDaemon` and
//!   `Binary::HandleCommand` own those.
//!
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new
//! verb cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Config_Command` and `Debug_Command` are private
//! helpers used by `Fn` alone.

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
pub fn Fn(
	Verb: Option<CLIVerbEnum>,
) -> Result<Outcome::RunOutcomeEnum, String> {
	match Verb {
		None => {
			Ok(Outcome::RunOutcomeEnum::Daemon { Config: None, Bind: None })
		},

		Some(CLIVerbEnum::Start { Config, Bind }) => {
			Ok(Outcome::RunOutcomeEnum::Daemon {
				Config: Config.map(|Each| Each.display().to_string()),

				Bind,
			})
		},

		Some(CLIVerbEnum::Status { Service, Verbose, JSON }) => {
			Ok(Outcome::RunOutcomeEnum::Command(Command::Status {
				service: Service,

				verbose: Verbose,

				json: JSON,
			}))
		},

		Some(CLIVerbEnum::Restart { Service, Force }) => {
			Ok(Outcome::RunOutcomeEnum::Command(Command::Restart {
				service: Service,

				force: Force,
			}))
		},

		Some(CLIVerbEnum::Config {
			Operation,
			Key,
			Value,
			Validate,
			JSON,
			Path,
		}) => {
			ConfigCommand::Fn(Operation, Key, Value, Validate, JSON, Path).map(
				|Each| Outcome::RunOutcomeEnum::Command(Command::Config(Each)),
			)
		},

		Some(CLIVerbEnum::Metrics { JSON, Service }) => {
			Ok(Outcome::RunOutcomeEnum::Command(Command::Metrics {
				json: JSON,

				service: Service,
			}))
		},

		Some(CLIVerbEnum::Logs { Service, Tail, Filter, Follow }) => {
			Ok(Outcome::RunOutcomeEnum::Command(Command::Logs {
				service: Service,

				tail: Tail,

				filter: Filter,

				follow: Follow,
			}))
		},

		Some(CLIVerbEnum::Debug {
			Operation,
			Service,
			JSON,
			Format,
			Verbose,
			Level,
		}) => {
			Ok(Outcome::RunOutcomeEnum::Command(Command::Debug(
				DebugCommand::Fn(
					Operation, Service, JSON, Format, Verbose, Level,
				),
			)))
		},
	}
}

use crate::CLI::{
	CommandTypes::Command::CommandTypesCommandEnum as Command,
	Verb::CLIVerbEnum,
};

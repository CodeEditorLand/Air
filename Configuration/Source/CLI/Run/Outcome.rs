//! # CLI::Run::Outcome: what one parsed verb asks the binary to do
//!
//! ## Contract
//!
//! - `RunOutcomeEnum`: `Daemon { Config, Bind }` starts the daemon with those
//!   options, and `Command(Command)` executes one CLI command through
//!   `Binary::HandleCommand`.
//! - `MUST` carry the daemon options as owned strings (mechanism:
//!   `Option<String>`).
//!
//! ## Limits
//!
//! - Carries no behaviour; `Binary::RunDaemon` and `Binary::HandleCommand` act
//!   on it.
//!
//! Because: the daemon start and the client commands are two different
//! processes, and the dispatcher's answer says which one this invocation is.

/// What one parsed verb asks the binary to do.
#[derive(Debug, Clone)]
pub enum RunOutcomeEnum {
	/// Start the daemon with the given options.
	Daemon {
		/// The configuration file the daemon reads.
		Config: Option<String>,

		/// The address the daemon binds.
		Bind: Option<String>,
	},

	/// Execute one CLI command.
	Command(crate::CLI::CommandTypes::Command::CommandTypesCommandEnum),
}

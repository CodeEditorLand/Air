//! # LibraryAir::CLI::Test: command-line parsing tests
//!
//! ## Contract
//!
//! - `Test::test_parse_status_command`: asserts
//!   `Root::CLIRootRow::try_parse_from` on `Air Status --Verbose` and `Run::Fn`
//!   yield `Command::Status` with `verbose == true`, `json == false` and
//!   `service == None`.
//! - `Test::test_parse_config_set`: asserts the parse of `Air Config Set --Key
//!   grpc.bind_address --Value [::1]:50053` yields
//!   `Command::Config(ConfigCommand::Set { key, value })` with both strings
//!   preserved.
//! - `Test::test_parse_start`: asserts `Air Start --Config air.toml --Bind
//!   [::1]:50053` yields `Run::Outcome::Daemon` with both options.
//! - `Test::test_lowercase_verb_is_refused`: a lowercase verb spelling fails
//!   the parse.
//! - `MUST` compile only under `#[cfg(test)]` and never enter the binary.
//! - Refuses an unexpected parsed variant by panicking (mechanism: `match` arm
//!   calling `panic!`).
//!
//! ## Limits
//!
//! - Covers these parses; other commands and parse-error paths are not
//!   asserted.
//!
//! Test harness: all parser cases share one `#[cfg(test)]` module.

#[cfg(test)]
mod Test {
	/// Parses `Air Status --Verbose` and asserts the flags and absent service.
	#[test]
	fn test_parse_status_command() {
		match Run(Root::CLIRootRow::try_parse_from([
			"Air",
			"Status",
			"--Verbose",
		])
		.expect("Status must parse")
		.Verb)
		.expect("Run must map Status")
		{
			Outcome::Command(Command::Status { service, verbose, json }) => {
				assert!(verbose);

				assert!(!json);

				assert!(service.is_none());
			},

			_ => {
				panic!("Expected Status command");
			},
		}
	}

	/// Parses `Air Config Set` and asserts the key and value are preserved.
	#[test]
	fn test_parse_config_set() {
		match Run(Root::CLIRootRow::try_parse_from([
			"Air",
			"Config",
			"Set",
			"--Key",
			"grpc.bind_address",
			"--Value",
			"[::1]:50053",
		])
		.expect("Config Set must parse")
		.Verb)
		.expect("Run must map Config Set")
		{
			Outcome::Command(Command::Config(ConfigCommand::Set {
				key,
				value,
			})) => {
				assert_eq!(key, "grpc.bind_address");

				assert_eq!(value, "[::1]:50053");
			},

			_ => {
				panic!("Expected Config Set command");
			},
		}
	}

	/// Parses `Air Start` and asserts the daemon options are carried.
	#[test]
	fn test_parse_start() {
		match Run(Root::CLIRootRow::try_parse_from([
			"Air",
			"Start",
			"--Config",
			"air.toml",
			"--Bind",
			"[::1]:50053",
		])
		.expect("Start must parse")
		.Verb)
		.expect("Run must map Start")
		{
			Outcome::Daemon { Config, Bind } => {
				assert_eq!(Config.as_deref(), Some("air.toml"));

				assert_eq!(Bind.as_deref(), Some("[::1]:50053"));
			},

			_ => {
				panic!("Expected Daemon outcome");
			},
		}
	}

	/// A lowercase verb spelling is refused by the parser.
	#[test]
	fn test_lowercase_verb_is_refused() {
		assert!(
			Root::CLIRootRow::try_parse_from(["Air", "status"]).is_err(),
			"a lowercase verb must not parse"
		);
	}

	use clap::Parser;

	use crate::CLI::{
		CommandTypes::{
			Command::CommandTypesCommandEnum as Command,
			ConfigCommand::ConfigurationCommand as ConfigCommand,
		},
		Root,
		Run::{Fn as Run, Outcome::RunOutcomeEnum as Outcome},
	};
}

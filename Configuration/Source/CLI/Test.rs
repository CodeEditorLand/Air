//! # Air::CLI::Test: command-line parsing tests
//!
//! ## Contract
//!
//! - `Test::test_parse_status_command`: asserts `CLIParser::parse` on `Air
//!   status --verbose` yields `Command::Status` with `verbose == true`, `json
//!   == false` and `service == None`.
//! - `Test::test_parse_config_set`: asserts `CLIParser::parse` on `Air config
//!   set grpc.bind_address [::1]:50053` yields
//!   `Command::Config(ConfigCommand::Set { key, value })` with both strings
//!   preserved.
//! - `MUST` compile only under `#[cfg(test)]` and never enter the binary.
//! - Refuses an unexpected parsed variant by panicking (mechanism: `match` arm
//!   calling `panic!`).
//!
//! ## Limits
//!
//! - Covers only these two parses; other commands and parse-error paths are not
//!   asserted.
//!
//! Test harness: both parser cases share one `#[cfg(test)]` module.

#[cfg(test)]
mod Test {
	use super::super::{
		CLIParser::CLIParser,
		CommandTypes::{
			Command::Enum as Command,
			ConfigCommand::Enum as ConfigCommand,
		},
	};

	/// Parses `Air status --verbose` and asserts the flags and absent service.
	#[test]
	fn test_parse_status_command() {
		let args = vec![
			"Air".to_string(),
			"status".to_string(),
			"--verbose".to_string(),
		];

		let cmd = CLIParser::parse(args).unwrap();

		match cmd {
			Command::Status { service, verbose, json } => {
				assert!(verbose);

				assert!(!json);

				assert!(service.is_none());
			},

			_ => {
				panic!("Expected Status command");
			},
		}
	}

	/// Parses `Air config set` and asserts the key and value are preserved.
	#[test]
	fn test_parse_config_set() {
		let args = vec![
			"Air".to_string(),
			"config".to_string(),
			"set".to_string(),
			"grpc.bind_address".to_string(),
			"[::1]:50053".to_string(),
		];

		let cmd = CLIParser::parse(args).unwrap();

		match cmd {
			Command::Config(ConfigCommand::Set { key, value }) => {
				assert_eq!(key, "grpc.bind_address");

				assert_eq!(value, "[::1]:50053");
			},

			_ => {
				panic!("Expected Config Set command");
			},
		}
	}
}

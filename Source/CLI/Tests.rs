//! # CLI::Tests: the command-line parsing tests
//!
//! ## What this is
//!
//! Covers parsing of the status command and of `config set`.
//!
//! ## What it refuses
//!
//! - A test that ships: the whole module is behind `#[cfg(test)]`, so it
//!   compiles only under test and never enters the binary.

#[cfg(test)]
mod Test {

	use super::super::{
		CliParser::CliParser,
		CommandTypes::{
			Command::Enum as Command,
			ConfigCommand::Enum as ConfigCommand,
		},
	};

	#[test]
	fn test_parse_status_command() {
		let args = vec![
			"Air".to_string(),
			"status".to_string(),
			"--verbose".to_string(),
		];

		let cmd = CliParser::parse(args).unwrap();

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

	#[test]
	fn test_parse_config_set() {
		let args = vec![
			"Air".to_string(),
			"config".to_string(),
			"set".to_string(),
			"grpc.bind_address".to_string(),
			"[::1]:50053".to_string(),
		];

		let cmd = CliParser::parse(args).unwrap();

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

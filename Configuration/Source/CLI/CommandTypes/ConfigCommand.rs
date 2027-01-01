//! # CLI::CommandTypes::ConfigCommand: configuration management sub-commands
//!
//! ## Contract
//!
//! - `Enum { Get, Set, Reload, Show, Validate }`: the configuration
//!   sub-commands with their inline key, value, validate, json and path fields.
//!
//! ## Limits
//!
//! - Carries no parsing or execution logic: `CLI::Run::Fn` builds it and
//!   `Binary::HandleCommand` dispatches it.

/// Configuration management sub-commands.
#[derive(Debug, Clone)]
pub enum ConfigurationCommand {
	/// Read one configuration key.
	Get {
		/// Configuration key in dot notation.
		key: String,
	},

	/// Write one configuration key.
	Set {
		/// Configuration key in dot notation.
		key: String,

		/// New value for the key.
		value: String,
	},

	/// Reload configuration from disk.
	Reload {
		/// Validate before applying.
		validate: bool,
	},

	/// Show the current configuration.
	Show {
		/// Emit JSON output.
		json: bool,
	},

	/// Validate a configuration file.
	Validate {
		/// Optional configuration file path.
		path: Option<String>,
	},
}

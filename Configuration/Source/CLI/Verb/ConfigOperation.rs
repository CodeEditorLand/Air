//! # CLI::Verb::ConfigOperation: the closed set of configuration operations
//!
//! ## Contract
//!
//! - `ConfigurationOperation`: `Get`, `Set`, `Reload`, `Show` and `Validate`, one variant per
//!   `Config` operation.
//! - `MUST` write out every value spelling with `#[value(name = "...")]`
//!   (mechanism: explicit attributes; no `rename_all`).
//! - Refuses a lowercase or unknown operation when clap parses the command line
//!   (mechanism: clap `ValueEnum`).
//!
//! ## Limits
//!
//! - Carries no behaviour; `CLI::Run::Fn` maps the operation and its flags to a
//!   `ConfigCommand::ConfigurationCommand`.
//!
//! Because: the operation is positional and closed, so a free-form string can
//! never reach the handler.

/// One `Config` operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ConfigurationOperation {

	/// Read one configuration key
	#[value(name = "Get")]
	Get,

	/// Write one configuration key
	#[value(name = "Set")]
	Set,

	/// Reload configuration from disk
	#[value(name = "Reload")]
	Reload,

	/// Show the current configuration
	#[value(name = "Show")]
	Show,

	/// Validate a configuration file
	#[value(name = "Validate")]
	Validate,
}

use clap::ValueEnum;

//! # LibraryAir::Configuration::AirConfiguration::Default5::LoggingConfig: logging configuration

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfiguration {
	/// Log level
	/// Validation: Must be one of: "trace", "debug", "info", "warn", "error"
	/// Default: "info"
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default5::DefaultLoggingLevel::Fn"
	)]
	pub Level: String,

	/// Log file path (default `Some("~/.Air/logs/Air.log")`).
	/// When `Some` and non-empty, passed to `ValidatePath`, which rejects
	/// empty paths, `..`, UNC/network prefixes and null bytes; `None` or an
	/// empty string is accepted.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default5::DefaultLoggingFilePath::Fn"
	)]
	pub FilePath: Option<String>,

	/// Enable console logging
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default5::DefaultLoggingConsoleEnabled::Fn"
	)]
	pub ConsoleEnabled: bool,

	/// Maximum log file size (MB)
	/// Validation: Range [1, 1000]
	/// Default: 10
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default6::DefaultLoggingMaxFileSize::Fn"
	)]
	pub MaxFileSizeMb: u32,

	/// Maximum log files to keep
	/// Validation: Range [1, 50]
	/// Default: 5
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default6::DefaultLoggingMaxFiles::Fn"
	)]
	pub MaxFiles: u32,
}

use serde::{Deserialize, Serialize};

//! # LibraryAir::Binary::Logging::LoggingSettings: resolved logging settings for one process

/// Resolved logging settings for one process.
pub(crate) struct LoggingLoggingSettings {
	/// Whether to use the JSON tracing format.
	pub(super) json_output: bool,

	/// Resolved log file path, if any.
	pub(super) file_path: Option<String>,

	/// Configured log level; `None` falls back to `RUST_LOG` plus `INFO`.
	pub(super) level: Option<String>,

	/// Rotation policy derived from the configuration, when a file path is
	/// resolved.
	pub(super) rotation: Option<LogRotationConfig>,
}

use LibraryAir::Logging::LogRotationConfig::LogRotationConfig::LogRotationConfiguration as LogRotationConfig;

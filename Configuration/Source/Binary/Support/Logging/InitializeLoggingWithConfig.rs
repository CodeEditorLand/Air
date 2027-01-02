//! # LibraryAir::Binary::Logging::InitializeLoggingWithConfig: initialize logging from the environment and, when supplied, the loaded configuration

/// Initialize logging from the environment and, when supplied, the loaded
/// configuration.
///
/// The configured `Logging.FilePath`, `Logging.Level` and rotation settings
/// are applied through the context logger; `AIR_LOG_FILE`, `AIR_LOG_DIR` and
/// `RUST_LOG` remain explicit environment overrides.
pub(crate) fn Fn(Config: Option<&ConfigurationAirConfiguration>) {
	let Settings = ResolveLoggingSettings(Config);

	match match Settings.rotation.clone() {
		Some(Rotation) => {
			LibraryAir::Logging::ContextLogger::Get::InitializeLoggerWithRotationAndLevel::Fn(
				Settings.json_output,

				Settings.file_path.clone(),

				Rotation,

				Settings.level.clone(),

				None,
			)
		},

		None => {
			LibraryAir::Logging::ContextLogger::Get::InitializeLoggerWithLevel::Fn(
				Settings.json_output,

				Settings.file_path.clone(),

				Settings.level.clone(),
			)
		},
	} {
		Ok(_) => {
			dev_log!(
				"lifecycle",

				"[Boot] Logging initialized - JSON: {}, Level: {}, Output: {}",

				Settings.json_output,

				Settings
					.level
					.clone()
					.unwrap_or_else(|| "env/default".to_string()),

				(match &Settings.file_path {
					Some(path) => format!("file: {}", path),

					None => "stdout/stderr".to_string(),
				})
			);
		},

		Err(e) => {
			// Fallback: ensure we can at least log errors to stderr
			Hosted::BestEffort_Stderr!(
				"[ERROR] Failed to initialize structured logging: {}\n",

				e
			);

			Hosted::BestEffort_Stderr!(
				"[ERROR] Logging will fall back to stderr-only output\n"
			);
		},
	}
}

use LibraryAir::dev_log;

use crate::{ConfigurationAirConfiguration, *};
use super::{
	LoggingSettings::LoggingLoggingSettings as LoggingSettings,
	ResolveLoggingSettings::Fn as ResolveLoggingSettings,
};

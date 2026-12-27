/// Resolve logging settings from the environment and, when available, the
/// loaded configuration.
///
/// File path precedence is `AIR_LOG_FILE`, then `AIR_LOG_DIR`, then the
/// configured `Logging.FilePath` (expanded and with its parent directory
/// created). `RUST_LOG` wins over `Logging.Level`; the rotation policy uses
/// `Logging.MaxFileSizeMb`/`MaxFiles` with daily rotation and compression off
/// so rotated files stay readable by the `Logs` command.
pub(crate) fn Fn(Config:Option<&Struct>) -> LoggingSettings {
	// Validate environment variables
	let json_output = match std::env::var("AIR_LOG_JSON") {
		Ok(val) if !val.is_empty() => {
			let normalized = val.to_lowercase();

			if normalized != "true" && normalized != "false" {
				Warn(format_args!(
					"Warning: Invalid AIR_LOG_JSON value '{}', expected \
					 'true' or 'false'. Using default: false",
					val
				));

				false
			} else {
				normalized == "true"
			}
		},

		Ok(_) => false,

		Err(_) => false,
	};

	// Validate log file path exists and is writable
	let mut log_file_path =
		std::env::var("AIR_LOG_FILE").ok().and_then(|path| {
			if path.is_empty() {
				None
			} else {
				// Check if directory exists for the log file
				match std::path::PathBuf::from(&path).parent() {
					Some(parent) => {
						if parent.as_os_str().is_empty() {
							// No parent directory, use current directory
							Some(path)
						} else if parent.exists() {
							Some(path)
						} else {
							Warn(format_args!(
								"Warning: Log file directory does not exist: \
								 {}. Logging to stdout only.",
								parent.display()
							));

							None
						}
					},

					None => Some(path),
				}
			}
		});

	// Mountain passes AIR_LOG_DIR rather than AIR_LOG_FILE. When no explicit
	// file is configured, write the daily log under that directory.
	if log_file_path.is_none() {
		if let Ok(Directory) = std::env::var("AIR_LOG_DIR") {
			if !Directory.is_empty() {
				let DirectoryPath = std::path::PathBuf::from(&Directory);

				if !DirectoryPath.exists() {
					if let Err(e) = std::fs::create_dir_all(&DirectoryPath) {
						Warn(format_args!(
							"Warning: Could not create log directory {}: \
							 {}. Logging to stdout only.",
							DirectoryPath.display(),
							e
						));
					} else {
						log_file_path = Some(
							DirectoryPath.join("Air.log").display().to_string(),
						);
					}
				} else {
					log_file_path = Some(
						DirectoryPath.join("Air.log").display().to_string(),
					);
				}
			}
		}
	}

	// Fall back to the configured Logging.FilePath when the environment does
	// not name a log file. Create its parent directory so the configured
	// default (`~/.Air/logs/Air.log`) works on a fresh profile.
	if log_file_path.is_none() {
		if let Some(Config) = Config {
			if let Some(ConfiguredPath) = Config.Logging.FilePath.as_ref() {
				let ConfiguredPath = ConfiguredPath.trim();

				if !ConfiguredPath.is_empty() {
					match ConfigurationManager::Struct::ExpandPath(
						ConfiguredPath,
					) {
						Ok(Expanded) => {
							if let Some(Parent) = Expanded.parent() {
								if !Parent.as_os_str().is_empty() {
									if let Err(e) =
										std::fs::create_dir_all(Parent)
									{
										Warn(format_args!(
											"Warning: Could not create log \
											 directory {}: {}",
											Parent.display(),
											e
										));
									}
								}
							}

							log_file_path =
								Some(Expanded.display().to_string());
						},

						Err(e) => {
							Warn(format_args!(
								"Warning: Invalid Logging.FilePath '{}': \
								 {}. Logging to stdout only.",
								ConfiguredPath, e
							));
						},
					}
				}
			}
		}
	}

	// An explicit RUST_LOG keeps the environment-filter behavior; otherwise
	// apply the configured level.
	let level = if std::env::var("RUST_LOG")
		.ok()
		.map(|Value| !Value.trim().is_empty())
		.unwrap_or(false)
	{
		None
	} else {
		Config
			.map(|Config| Config.Logging.Level.clone())
			.filter(|Level| !Level.trim().is_empty())
	};

	// Build a rotation policy only when a configuration and a file path are
	// available.
	let rotation = match (Config, log_file_path.as_ref()) {
		(Some(Config), Some(LogPath)) => {
			let LogPathBuf = Path::new(LogPath);

			let Directory = LogPathBuf
				.parent()
				.filter(|Parent| !Parent.as_os_str().is_empty())
				.unwrap_or_else(|| Path::new("."))
				.display()
				.to_string();

			Some(LogRotationConfig {
				Compress:false,

				LogDirectory:Directory,

				LogFilePrefix:LogPathBuf
					.file_name()
					.and_then(|Name| Name.to_str())
					.unwrap_or("Air.log")
					.to_string(),

				MaxFileSizeBytes:(Config.Logging.MaxFileSizeMb as u64)
					.max(1)
					.saturating_mul(1024 * 1024),

				MaxFiles:Config.Logging.MaxFiles as usize,

				Rotation:LogRotation::Daily,
			})
		},

		_ => None,
	};

	LoggingSettings { file_path:log_file_path, json_output, level, rotation }
}

use crate::*;
use super::LoggingSettings::Struct as LoggingSettings;

/// Best-effort standard error write: logging setup must never abort the
/// process when its inherited stderr pipe is closed.
fn Warn(Arguments:std::fmt::Arguments<'_>) {
	let _ = std::io::Write::write_fmt(
		&mut std::io::stderr(),
		std::format_args!("{}\n", Arguments),
	);
}

//! # LibraryAir::Logging::ContextLogger: context-aware structured logger
//!
//! ## Contract
//!
//! - `ContextLogger::New(<JSON>, <LogFilePath>) -> Self`: logger with the given
//!   output flags and a default sensitive-data filter.
//! - `ContextLogger::WithRotation(<JSON>, <LogFilePath>, <RotationConfig>) ->
//!   Result<Self>`: validates and stores the rotation configuration.
//! - `ContextLogger::WithSensitiveFilter(Self, <Config>) -> Result<Self>`:
//!   replaces the filter with one built from `Config`.
//! - `ContextLogger::WithLevel(Self, Option<String>) -> Self`: stores the
//!   configured log level (empty values are ignored).
//! - `ContextLogger::Initialize(&self) -> Result<()>`: installs the global
//!   `tracing` subscriber once per logger (JSON or text to stderr, plus an
//!   optional rotating file appender at `LogFilePath`) and logs the result.
//!   The file appender's `WorkerGuard` is retained in a process-wide static so
//!   the non-blocking writer keeps running after `Initialize` returns.
//! - `Info`, `Debug`, `Warn` and `Error(&self, <Message>)`: filter the message
//!   and log it through `dev_log!`, prefixed with the current `LogContext`
//!   fields when set.
//! - `GetLogger() -> &'static ContextLogger`: global instance, defaulting to
//!   text output with no file.
//! - `ShutdownLogger()`: drops the retained file-writer guard so pending
//!   non-blocking log lines are flushed before process exit.
//! - `InitializeLogger`, `InitializeLoggerWithLevel`,
//!   `InitializeLoggerWithRotation` and
//!   `InitializeLoggerWithRotationAndLevel`: build, initialize and store the
//!   global logger.
//! - Refuses an invalid rotation or sensitive-data configuration:
//!   `WithRotation` and `WithSensitiveFilter` return `Result` errors
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Without a `rotation_config` the file appender is
//!   `tracing_appender::rolling::daily`; with one, a `RotatingFileWriter`
//!   built on `LogManager` applies `MaxFileSizeBytes`, `MaxFiles`, `Compress`
//!   and the `Daily`/`Hourly`/`Minutely`/`Never` rotation strategy.
//! - `log_level` is used as an `EnvFilter` directive when set; when it is
//!   unset the logger falls back to `RUST_LOG` plus an `INFO` directive.
//! - `Initialize` calls `registry.init()`, which panics if a global subscriber
//!   was already installed by another path.
//! - `Info`, `Debug`, `Warn` and `Error` do not emit `tracing` events and do
//!   not filter by level; `Info` and `Debug` produce identical output.
//! - `InitializeLogger` and `InitializeLoggerWithRotation` ignore the result of
//!   storing the logger, so an already-set global instance stays.
//! - The `initialized` flag is per `ContextLogger` instance, not global. It is
//!   claimed before the subscriber is installed, so a panicking or failed
//!   install leaves it set and a retry returns `Ok` without installing again.

use std::{
	io::Write as _,
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use tracing_subscriber::{fmt::format::FmtSpan, prelude::*};
use tracing_appender::rolling::Rotation;

use crate::{
	Logging::{
		LogContext::{GetLogContext, LogContext},
		LogManager::LogManager,
		LogRotationConfig::{LogRotation, LogRotationConfig},
		SensitiveDataConfig::SensitiveDataConfig,
		SensitiveDataFilter::SensitiveDataFilter,
	},
	Result,
	dev_log,
};

/// Context-aware logger holding output flags, an optional rotation
/// configuration and the sensitive-data filter.
#[derive(Debug, Clone)]
pub struct ContextLogger {
	/// Whether `Initialize` installs the JSON tracing format.
	json_output:bool,

	/// Optional log file path used for the daily appender.
	log_file_path:Option<String>,

	/// Validated rotation configuration used by `Initialize` when a file path
	/// is set.
	rotation_config:Option<LogRotationConfig>,

	/// Optional configured log level; `None` falls back to `RUST_LOG` plus
	/// `INFO`.
	log_level:Option<String>,

	/// Filter applied to every message before logging.
	sensitive_filter:Arc<SensitiveDataFilter>,

	/// Whether this logger instance has installed the subscriber.
	initialized:Arc<AtomicBool>,
}

impl ContextLogger {
	/// Create a logger with the given output flags and a default
	/// sensitive-data filter.
	pub fn New(json_output:bool, log_file_path:Option<String>) -> Self {
		Self {
			initialized:Arc::new(AtomicBool::new(false)),

			json_output,

			log_level:None,

			log_file_path,

			rotation_config:None,

			sensitive_filter:Arc::new(SensitiveDataFilter::default()),
		}
	}

	/// Validate and store `rotation_config` alongside the output flags.
	///
	/// # Errors
	///
	/// Returns the error from `LogRotationConfig::Validate`.
	pub fn WithRotation(
		json_output:bool,

		log_file_path:Option<String>,

		rotation_config:LogRotationConfig,
	) -> Result<Self> {
		rotation_config.Validate()?;

		Ok(Self {
			initialized:Arc::new(AtomicBool::new(false)),
			json_output,
			log_level:None,
			log_file_path,
			rotation_config:Some(rotation_config),
			sensitive_filter:Arc::new(SensitiveDataFilter::default()),
		})
	}

	/// Replace the sensitive-data filter with one built from `Config`.
	///
	/// # Errors
	///
	/// Returns the error from `SensitiveDataFilter::new`.
	pub fn WithSensitiveFilter(
		mut self,

		Config:SensitiveDataConfig,
	) -> Result<Self> {
		self.sensitive_filter = Arc::new(SensitiveDataFilter::new(Config)?);

		Ok(self)
	}

	/// Store the configured log level; an empty or whitespace-only value
	/// clears it so `Initialize` falls back to the environment filter.
	pub fn WithLevel(mut self, log_level:Option<String>) -> Self {
		self.log_level = log_level
			.map(|Level| Level.trim().to_string())
			.filter(|Level| !Level.is_empty());

		self
	}

	/// Install the global `tracing` subscriber for this logger instance and
	/// mark it initialized; a second call on the same instance returns `Ok`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	///
	/// # Panics
	///
	/// Panics if a global tracing subscriber was already installed elsewhere.
	pub fn Initialize(&self) -> Result<()> {
		// Claim initialization before installing the subscriber: a second
		// call sees the flag set and returns `Ok`, so only one caller
		// installs the global subscriber and `registry.init()` cannot run
		// twice.
		if self.initialized.swap(true, Ordering::AcqRel) {
			return Ok(());
		}

		let filter = match self.log_level.as_deref() {
			Some(Level) => {
				tracing_subscriber::EnvFilter::try_new(Level).unwrap_or_else(
					|_| tracing_subscriber::EnvFilter::new("info"),
				)
			},

			None => tracing_subscriber::EnvFilter::from_default_env()
				.add_directive(
					tracing_subscriber::filter::LevelFilter::INFO.into(),
				),
		};

		// Build the optional file writer once; the concrete `NonBlocking`
		// type is the same for both the rotating and the daily appender, so
		// the JSON and text branches below can each move it into their layer.
		let (FileWriter, FileGuard) = match self.log_file_path {
			Some(ref LogPath) => {
				match self.rotation_config {
					Some(ref RotationConfig) => {
						let Rotating =
							RotatingFileWriter::New(LogPath, RotationConfig)?;

						let (Writer, Guard) =
							tracing_appender::non_blocking(Rotating);

						(Some(Writer), Some(Guard))
					},

					None => {
						let LogPath = Path::new(LogPath);

						let Directory = LogPath
							.parent()
							.filter(|Parent| {
								!Parent.as_os_str().is_empty()
							})
							.unwrap_or_else(|| Path::new("."));

						let FileName = LogPath
							.file_name()
							.unwrap_or_else(|| std::ffi::OsStr::new("Air.log"));

						let Appender = tracing_appender::rolling::daily(
							Directory, FileName,
						);

						let (Writer, Guard) =
							tracing_appender::non_blocking(Appender);

						(Some(Writer), Some(Guard))
					},
				}
			},

			None => (None, None),
		};

		// Keep the worker guard alive for the process lifetime; dropping it
		// here would stop the non-blocking file writer after initialization.
		if let Some(Guard) = FileGuard {
			RetainFileGuard(Guard);
		}

		if self.json_output {
			// JSON output format
			let fmt_layer = tracing_subscriber::fmt::layer()
				.json()
				.with_current_span(true)
				.with_span_list(false)
				.with_target(true)
				.with_file(true)
				.with_line_number(true)
				.with_writer(std::io::stderr)
				.with_ansi(false)
				.with_span_events(FmtSpan::FULL);

			let registry =
				tracing_subscriber::registry().with(filter).with(fmt_layer);

			// Set up log file if specified
			match FileWriter {
				Some(Writer) => {
					registry
						.with(
							tracing_subscriber::fmt::layer()
								.json()
								.with_current_span(true)
								.with_span_list(false)
								.with_target(true)
								.with_file(true)
								.with_line_number(true)
								.with_writer(Writer)
								.with_ansi(false)
								.with_span_events(FmtSpan::FULL),
						)
						.init();
				},

				None => {
					registry.init();
				},
			}
		} else {
			// Standard text output format
			let fmt_layer = tracing_subscriber::fmt::layer()
				.with_target(true)
				.with_file(true)
				.with_line_number(true)
				.with_writer(std::io::stderr)
				.with_ansi(true)
				.with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

			let registry =
				tracing_subscriber::registry().with(filter).with(fmt_layer);

			// Set up log file if specified
			match FileWriter {
				Some(Writer) => {
					registry
						.with(
							tracing_subscriber::fmt::layer()
								.with_target(true)
								.with_file(true)
								.with_line_number(true)
								.with_writer(Writer)
								.with_ansi(false)
								.with_span_events(
									FmtSpan::NEW | FmtSpan::CLOSE,
								),
						)
						.init();
				},

				None => {
					registry.init();
				},
			}
		}

		Compositional::Logged!(
			dev_log,
			"air",
			"[Logging] ContextLogger initialized - JSON output: {}",
			self.json_output
		);

		Ok(())
	}

	/// Filter the message and log it through `dev_log!` with the current
	/// context fields when set.
	pub fn Info(&self, message:impl Into<String>) { self.Log(message, ""); }

	/// Filter and log the message exactly like `Info` (no level prefix).
	pub fn Debug(&self, message:impl Into<String>) { self.Log(message, ""); }

	/// Filter the message and log it through `dev_log!` with a `warn: `
	/// prefix and the current context fields when set.
	pub fn Warn(&self, message:impl Into<String>) {
		self.Log(message, "warn: ");
	}

	/// Filter the message and log it through `dev_log!` with an `error: `
	/// prefix and the current context fields when set.
	pub fn Error(&self, message:impl Into<String>) {
		self.Log(message, "error: ");
	}

	/// Filter the message and log it under `prefix` with the current context
	/// fields when set.
	fn Log(&self, message:impl Into<String>, prefix:&str) {
		let msg = self.sensitive_filter.Filter(&message.into());

		match GetLogContext() {
			Some(Context) => {
				Compositional::Logged!(
					dev_log,
					"air",
					"{}[{}] req={} trace={} span={} {}",
					prefix,
					Context.Operation,
					Context.RequestID,
					Context.TraceID,
					Context.SpanID,
					msg
				);
			},

			None => {
				Compositional::Logged!(dev_log, "air", "{}{}", prefix, msg);
			},
		}
	}
}

/// Process-wide holder for the non-blocking file writer's `WorkerGuard`.
///
/// The guard must outlive `Initialize`; dropping it stops the writer worker
/// and the daemon would stop writing to its log file after startup.
static FileWriterGuard:Mutex<Option<tracing_appender::non_blocking::WorkerGuard>> =
	Mutex::new(None);

/// Store `Guard` in the process-wide slot, replacing and dropping any
/// previous guard.
fn RetainFileGuard(Guard:tracing_appender::non_blocking::WorkerGuard) {
	if let Ok(mut Slot) = FileWriterGuard.lock() {
		*Slot = Some(Guard);
	}
}

/// Drop the retained file-writer guard, flushing pending non-blocking log
/// lines. Safe to call when no file writer is active.
pub fn ShutdownLogger() {
	let Guard = FileWriterGuard
		.lock()
		.ok()
		.and_then(|mut Slot| Slot.take());

	drop(Guard);
}

/// File writer that appends through `LogManager` so the configured rotation
/// policy (size, time, compression and retention) applies to tracing output.
struct RotatingFileWriter {
	/// Current log file path.
	Path:PathBuf,

	/// Rotation and retention policy shared with the writer.
	Manager:Arc<LogManager>,

	/// Time-based rotation strategy.
	Rotation:LogRotation,

	/// Period number of the last write, used to detect a time boundary.
	LastPeriod:u64,
}

impl RotatingFileWriter {
	/// Build a writer for `LogPath` using `Config`'s size, retention and
	/// rotation settings; the directory and file name come from `LogPath` so
	/// the configured `Logging.FilePath` wins over `Config`'s defaults.
	fn New(LogPath:&str, Config:&LogRotationConfig) -> Result<Self> {
		let LogPathBuf = PathBuf::from(LogPath);

		let Directory = LogPathBuf
			.parent()
			.filter(|Parent| !Parent.as_os_str().is_empty())
			.unwrap_or_else(|| Path::new("."))
			.display()
			.to_string();

		let Prefix = LogPathBuf
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("Air.log")
			.to_string();

		let ManagerConfig = LogRotationConfig {
			Compress:Config.Compress,

			LogDirectory:Directory,

			LogFilePrefix:Prefix,

			MaxFileSizeBytes:Config.MaxFileSizeBytes,

			MaxFiles:Config.MaxFiles,

			Rotation:Config.Rotation,
		};

		let Manager = Arc::new(LogManager::new(ManagerConfig)?);

		Manager.SetCurrentFile(&LogPathBuf);

		Ok(Self {
			LastPeriod:Self::CurrentPeriod(Config.Rotation),

			Manager,

			Path:LogPathBuf,

			Rotation:Config.Rotation,
		})
	}

	/// Return the current period index for `Rotation`; `Never` returns `0`.
	fn CurrentPeriod(Rotation:LogRotation) -> u64 {
		let Seconds = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Elapsed| Elapsed.as_secs())
			.unwrap_or(0);

		match Rotation {
			LogRotation::Minutely => Seconds / 60,

			LogRotation::Hourly => Seconds / 3_600,

			LogRotation::Daily => Seconds / 86_400,

			LogRotation::Never => 0,
		}
	}
}

impl std::io::Write for RotatingFileWriter {
	fn write(&mut self, Buf:&[u8]) -> std::io::Result<usize> {
		if self.Rotation != LogRotation::Never {
			let Period = Self::CurrentPeriod(self.Rotation);

			if Period != self.LastPeriod {
				self.LastPeriod = Period;

				let _ = self.Manager.RotateNow();
			}
		}

		let mut File = std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(&self.Path)?;

		let Written = File.write(Buf)?;

		drop(File);

		let _ = self.Manager.RecordWrite(Written);

		Ok(Written)
	}

	fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Global logger instance, initialized on first access.
static LoggerInstance:std::sync::OnceLock<ContextLogger> =
	std::sync::OnceLock::new();

/// Return the global logger, initializing a text logger with no file on
/// first access.
pub fn GetLogger() -> &'static ContextLogger {
	LoggerInstance.get_or_init(|| ContextLogger::New(false, None))
}

/// Build, initialize and store the global logger with the given output
/// flags and optional file path.
///
/// # Errors
///
/// Returns the error from `ContextLogger::Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn InitializeLogger(
	json_output:bool,

	log_file_path:Option<String>,
) -> Result<()> {
	InitializeLoggerWithLevel(json_output, log_file_path, None)
}

/// Build, initialize and store the global logger with an optional configured
/// log level.
///
/// # Errors
///
/// Returns the error from `ContextLogger::Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn InitializeLoggerWithLevel(
	json_output:bool,

	log_file_path:Option<String>,

	log_level:Option<String>,
) -> Result<()> {
	let logger = ContextLogger::New(json_output, log_file_path)
		.WithLevel(log_level);

	logger.Initialize()?;

	let _old = LoggerInstance.set(logger);

	Ok(())
}

/// Build a logger with validated rotation and optional sensitive-data
/// configuration, initialize it and store it globally.
///
/// # Errors
///
/// Returns an error from `WithRotation`, `WithSensitiveFilter` or
/// `Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn InitializeLoggerWithRotation(
	json_output:bool,

	log_file_path:Option<String>,

	rotation_config:LogRotationConfig,

	sensitive_config:Option<SensitiveDataConfig>,
) -> Result<()> {
	InitializeLoggerWithRotationAndLevel(
		json_output,
		log_file_path,
		rotation_config,
		None,
		sensitive_config,
	)
}

/// Build a logger with validated rotation, an optional configured log level
/// and optional sensitive-data configuration, initialize it and store it
/// globally.
///
/// # Errors
///
/// Returns an error from `WithRotation`, `WithSensitiveFilter` or
/// `Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn InitializeLoggerWithRotationAndLevel(
	json_output:bool,

	log_file_path:Option<String>,

	rotation_config:LogRotationConfig,

	log_level:Option<String>,

	sensitive_config:Option<SensitiveDataConfig>,
) -> Result<()> {
	let mut logger = ContextLogger::WithRotation(
		json_output,
		log_file_path,
		rotation_config,
	)?;

	logger = logger.WithLevel(log_level);

	match sensitive_config {
		Some(sensitive_config) => {
			logger = logger.WithSensitiveFilter(sensitive_config)?;
		},

		None => {},
	}

	logger.Initialize()?;

	let _old = LoggerInstance.set(logger);

	Ok(())
}

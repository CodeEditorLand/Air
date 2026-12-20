//! # Air::Logging::ContextLogger: context-aware structured logger
//!
//! ## Contract
//!
//! - `ContextLogger::New(<JSON>, <LogFilePath>) -> Self`: logger with the given
//!   output flags and a default sensitive-data filter.
//! - `ContextLogger::WithRotation(<JSON>, <LogFilePath>, <RotationConfig>) ->
//!   Result<Self>`: validates and stores the rotation configuration.
//! - `ContextLogger::WithSensitiveFilter(Self, <Config>) -> Result<Self>`:
//!   replaces the filter with one built from `Config`.
//! - `ContextLogger::Initialize(&self) -> Result<()>`: installs the global
//!   `tracing` subscriber once per logger (JSON or text to stderr, plus an
//!   optional daily file appender at `LogFilePath`) and logs the result.
//! - `Info`, `Debug`, `Warn` and `Error(&self, <Message>)`: filter the message
//!   and log it through `dev_log!`, prefixed with the current `LogContext`
//!   fields when set.
//! - `GetLogger() -> &'static ContextLogger`: global instance, defaulting to
//!   text output with no file.
//! - `InitializeLogger` and `InitializeLoggerWithRotation`: build, initialize
//!   and store the global logger.
//! - Refuses an invalid rotation or sensitive-data configuration:
//!   `WithRotation` and `WithSensitiveFilter` return `Result` errors
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `rotation_config` is validated and stored but never read; the file
//!   appender is always `tracing_appender::rolling::daily`.
//! - The `non_blocking` file writer's `WorkerGuard` is dropped at the end of
//!   `Initialize`, so the file writer's worker stops after initialization.
//! - `Initialize` calls `registry.init()`, which panics if a global subscriber
//!   was already installed by another path.
//! - `Info`, `Debug`, `Warn` and `Error` do not emit `tracing` events and do
//!   not filter by level; `Info` and `Debug` produce identical output.
//! - `InitializeLogger` and `InitializeLoggerWithRotation` ignore the result of
//!   storing the logger, so an already-set global instance stays.
//! - The `initialized` flag is per `ContextLogger` instance, not global. It is
//!   claimed before the subscriber is installed, so a panicking install leaves
//!   it set and a retry returns `Ok` without installing again.

use std::{
	path::Path,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use tracing_subscriber::{fmt::format::FmtSpan, prelude::*};

use tracing_appender::rolling::Rotation;

use crate::{
	Logging::{
		LogContext::{GetLogContext, LogContext},
		LogRotationConfig::LogRotationConfig,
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

	/// Validated rotation configuration; never read by `Initialize`.
	rotation_config:Option<LogRotationConfig>,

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

		let filter = tracing_subscriber::EnvFilter::from_default_env()
			.add_directive(
				tracing_subscriber::filter::LevelFilter::INFO.into(),
			);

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
			match self.log_file_path {
				Some(ref log_path) => {
					let log_dir = std::path::Path::new(log_path)
						.parent()
						.unwrap_or(std::path::Path::new("."));

					let log_file = std::path::Path::new(log_path)
						.file_name()
						.unwrap_or(std::ffi::OsStr::new("Air.log"));

					let file_appender =
						tracing_appender::rolling::daily(log_dir, log_file);

					let (non_blocking, _guard) =
						tracing_appender::non_blocking(file_appender);

					let file_layer = tracing_subscriber::fmt::layer()
						.json()
						.with_current_span(true)
						.with_span_list(false)
						.with_target(true)
						.with_file(true)
						.with_line_number(true)
						.with_writer(non_blocking)
						.with_ansi(false)
						.with_span_events(FmtSpan::FULL);

					registry.with(file_layer).init();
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
			match self.log_file_path {
				Some(ref log_path) => {
					let log_dir = std::path::Path::new(log_path)
						.parent()
						.unwrap_or(std::path::Path::new("."));

					let log_file = std::path::Path::new(log_path)
						.file_name()
						.unwrap_or(std::ffi::OsStr::new("Air.log"));

					let file_appender =
						tracing_appender::rolling::daily(log_dir, log_file);

					let (non_blocking, _guard) =
						tracing_appender::non_blocking(file_appender);

					let file_layer = tracing_subscriber::fmt::layer()
						.with_target(true)
						.with_file(true)
						.with_line_number(true)
						.with_writer(non_blocking)
						.with_ansi(false)
						.with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

					registry.with(file_layer).init();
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
	pub fn Info(&self, message:impl Into<String>) {
		let msg = self.sensitive_filter.Filter(&message.into());

		match GetLogContext() {
			Some(Context) => {
				Compositional::Logged!(
					dev_log,

					"air",

					"[{}] req={} trace={} span={} {}",

					Context.Operation,

					Context.RequestID,

					Context.TraceID,

					Context.SpanID,

					msg
				);
			},

			None => {
				Compositional::Logged!(dev_log, "air", "{}", msg);
			},
		}
	}

	/// Filter and log the message exactly like `Info` (no level prefix).
	pub fn Debug(&self, message:impl Into<String>) {
		let msg = self.sensitive_filter.Filter(&message.into());

		match GetLogContext() {
			Some(Context) => {
				Compositional::Logged!(
					dev_log,

					"air",

					"[{}] req={} trace={} span={} {}",

					Context.Operation,

					Context.RequestID,

					Context.TraceID,

					Context.SpanID,

					msg
				);
			},

			None => {
				Compositional::Logged!(dev_log, "air", "{}", msg);
			},
		}
	}

	/// Filter the message and log it through `dev_log!` with a `warn: `
	/// prefix and the current context fields when set.
	pub fn Warn(&self, message:impl Into<String>) {
		let msg = self.sensitive_filter.Filter(&message.into());

		match GetLogContext() {
			Some(Context) => {
				Compositional::Logged!(
					dev_log,

					"air",

					"warn: [{}] req={} trace={} span={} {}",

					Context.Operation,

					Context.RequestID,

					Context.TraceID,

					Context.SpanID,

					msg
				);
			},

			None => {
				Compositional::Logged!(dev_log, "air", "warn: {}", msg);
			},
		}
	}

	/// Filter the message and log it through `dev_log!` with an `error: `
	/// prefix and the current context fields when set.
	pub fn Error(&self, message:impl Into<String>) {
		let msg = self.sensitive_filter.Filter(&message.into());

		match GetLogContext() {
			Some(Context) => {
				Compositional::Logged!(
					dev_log,

					"air",

					"error: [{}] req={} trace={} span={} {}",

					Context.Operation,

					Context.RequestID,

					Context.TraceID,

					Context.SpanID,

					msg
				);
			},

			None => {
				Compositional::Logged!(dev_log, "air", "error: {}", msg);
			},
		}
	}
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

	let logger = ContextLogger::New(json_output, log_file_path);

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

	let mut logger = ContextLogger::WithRotation(
		json_output,

		log_file_path,

		rotation_config,
	)?;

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

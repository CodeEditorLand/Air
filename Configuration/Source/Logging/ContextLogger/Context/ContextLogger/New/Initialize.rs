//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger::New::Initialize: install the global `tracing` subscriber for this logger instance and mark it initialized; a second call on the same instance returns `Ok`

impl ContextContextLogger {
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

			None => {
				tracing_subscriber::EnvFilter::from_default_env().add_directive(
					tracing_subscriber::filter::LevelFilter::INFO.into(),
				)
			},
		};

		// Build the optional file writer once; the concrete `NonBlocking`
		// type is the same for both the rotating and the daily appender, so
		// the JSON and text branches below can each move it into their layer.
		let (FileWriter, FileGuard) = match self.log_file_path {
			Some(ref LogPath) => {
				match self.rotation_config {
					Some(ref RotationConfig) => {
						let (Writer, Guard) = tracing_appender::non_blocking(
							RotatingFileWriter::New(LogPath, RotationConfig)?,
						);

						(Some(Writer), Some(Guard))
					},

					None => {
						let LogPath = Path::new(LogPath);

						let Directory = LogPath
							.parent()
							.filter(|Parent| !Parent.as_os_str().is_empty())
							.unwrap_or_else(|| Path::new("."));

						let (Writer, Guard) = tracing_appender::non_blocking(
							tracing_appender::rolling::daily(
								Directory,
								LogPath.file_name().unwrap_or_else(|| {
									std::ffi::OsStr::new("Air.log")
								}),
							),
						);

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
}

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
		ContextLogger::Context::{
			ContextLogger::ContextContextLogger,
			RetainFileGuard::Fn as RetainFileGuard,
			RotatingFileWriter::ContextRotatingFileWriter as RotatingFileWriter,
		},
		LogContext::{
			GetLogContext::Fn as GetLogContext,
			LogContext::LogContextLogContext as LogContext,
		},
		LogManager::LoggingLogManager as LogManager,
		LogRotationConfig::{
			LogRotation::LogRotationConfigurationLogRotation as LogRotation,
			LogRotationConfig::LogRotationConfiguration as LogRotationConfig,
		},
		SensitiveDataConfig::SensitiveDataConfiguration as SensitiveDataConfig,
		SensitiveDataFilter::LoggingSensitiveDataFilter as SensitiveDataFilter,
	},
	Result,
	dev_log,
};

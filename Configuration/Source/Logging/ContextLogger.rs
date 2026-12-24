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
//!   optional rotating file appender at `LogFilePath`) and logs the result. The
//!   file appender's `WorkerGuard` is retained in a process-wide static so the
//!   non-blocking writer keeps running after `Initialize` returns.
//! - `Info`, `Debug`, `Warn` and `Error(&self, <Message>)`: filter the message
//!   and log it through `dev_log!`, prefixed with the current `LogContext`
//!   fields when set.
//! - `GetLogger() -> &'static ContextLogger`: global instance, defaulting to
//!   text output with no file.
//! - `ShutdownLogger()`: drops the retained file-writer guard so pending
//!   non-blocking log lines are flushed before process exit.
//! - `InitializeLogger`, `InitializeLoggerWithLevel`,
//!   `InitializeLoggerWithRotation` and `InitializeLoggerWithRotationAndLevel`:
//!   build, initialize and store the global logger.
//! - Refuses an invalid rotation or sensitive-data configuration:
//!   `WithRotation` and `WithSensitiveFilter` return `Result` errors
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Without a `rotation_config` the file appender is
//!   `tracing_appender::rolling::daily`; with one, a `RotatingFileWriter` built
//!   on `LogManager` applies `MaxFileSizeBytes`, `MaxFiles`, `Compress` and the
//!   `Daily`/`Hourly`/`Minutely`/`Never` rotation strategy.
//! - `log_level` is used as an `EnvFilter` directive when set; when it is unset
//!   the logger falls back to `RUST_LOG` plus an `INFO` directive.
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

use crate::Logging::LogContext::GetLogContext::Fn as GetLogContext;
use crate::Logging::LogContext::LogContext::Struct as LogContext;
use crate::Logging::LogManager::Struct as LogManager;
use crate::Logging::LogRotationConfig::LogRotation::Enum as LogRotation;
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct as LogRotationConfig;
use crate::Logging::SensitiveDataConfig::Struct as SensitiveDataConfig;
use crate::Logging::SensitiveDataFilter::Struct as SensitiveDataFilter;
use crate::Result;
use crate::dev_log;

pub mod Context;

pub mod Get;

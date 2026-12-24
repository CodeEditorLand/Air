//! # LibraryAir::Binary::Logging: daemon logging bootstrap

//! ## Contract
//!
//! - `LoggingSettings`, `ResolveLoggingSettings`, `InitializeLogging` and
//!   `InitializeLoggingWithConfig`: resolve logging settings from the
//!   environment and configuration and install the context logger.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one step.

pub mod LoggingSettings;

pub mod ResolveLoggingSettings;

pub mod InitializeLogging;

pub mod InitializeLoggingWithConfig;

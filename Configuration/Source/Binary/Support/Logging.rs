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

#[path = "Logging/LoggingSettings.rs"]
pub mod LoggingSettings;

#[path = "Logging/ResolveLoggingSettings.rs"]
pub mod ResolveLoggingSettings;

#[path = "Logging/InitializeLogging.rs"]
pub mod InitializeLogging;

#[path = "Logging/InitializeLoggingWithConfig.rs"]
pub mod InitializeLoggingWithConfig;

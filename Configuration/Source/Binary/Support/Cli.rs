//! # LibraryAir::Binary::Cli: CLI command dispatch

//! ## Contract
//!
//! - `HandleCommand`, `ValidateCommand`, `ConnectDaemonProvider`,
//!   `AttemptDaemonConnection`, `AttemptDaemonConnectionWithRetry`,
//!   `ConfigSections` and `ConfigurationSectionUpdates`: execute and validate
//!   the CLI verbs and build the per-section configuration updates.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod HandleCommand;

pub mod ValidateCommand;

pub mod ConnectDaemonProvider;

pub mod AttemptDaemonConnectionWithRetry;

pub mod AttemptDaemonConnection;

pub mod ConfigSections;

pub mod ConfigurationSectionUpdates;

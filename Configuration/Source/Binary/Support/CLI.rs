//! # LibraryAir::Binary::CLI: CLI command dispatch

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

#[path = "CLI/HandleCommand.rs"]
pub mod HandleCommand;

#[path = "CLI/ValidateCommand.rs"]
pub mod ValidateCommand;

#[path = "CLI/ConnectDaemonProvider.rs"]
pub mod ConnectDaemonProvider;

#[path = "CLI/AttemptDaemonConnectionWithRetry.rs"]
pub mod AttemptDaemonConnectionWithRetry;

#[path = "CLI/AttemptDaemonConnection.rs"]
pub mod AttemptDaemonConnection;

#[path = "CLI/ConfigSections.rs"]
pub mod ConfigSections;

#[path = "CLI/ConfigurationSectionUpdates.rs"]
pub mod ConfigurationSectionUpdates;

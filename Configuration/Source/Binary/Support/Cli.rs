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

#[path = "Cli/HandleCommand.rs"]
pub mod HandleCommand;

#[path = "Cli/ValidateCommand.rs"]
pub mod ValidateCommand;

#[path = "Cli/ConnectDaemonProvider.rs"]
pub mod ConnectDaemonProvider;

#[path = "Cli/AttemptDaemonConnectionWithRetry.rs"]
pub mod AttemptDaemonConnectionWithRetry;

#[path = "Cli/AttemptDaemonConnection.rs"]
pub mod AttemptDaemonConnection;

#[path = "Cli/ConfigSections.rs"]
pub mod ConfigSections;

#[path = "Cli/ConfigurationSectionUpdates.rs"]
pub mod ConfigurationSectionUpdates;

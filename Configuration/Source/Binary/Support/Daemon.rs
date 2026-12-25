//! # LibraryAir::Binary::Daemon: daemon lifecycle

//! ## Contract
//!
//! - `RunDaemon`, `WaitForShutdownSignal`, `ValidateEnvironment` and
//!   `ValidateConfiguration`: the daemon boot, signal wait and preflight
//!   checks.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one step.

#[path = "Daemon/RunDaemon.rs"]
pub mod RunDaemon;

#[path = "Daemon/WaitForShutdownSignal.rs"]
pub mod WaitForShutdownSignal;

#[path = "Daemon/ValidateEnvironment.rs"]
pub mod ValidateEnvironment;

#[path = "Daemon/ValidateConfiguration.rs"]
pub mod ValidateConfiguration;

//! # LibraryAir::Binary::Daemon: daemon lifecycle

//! ## Contract
//!
//! - `RunDaemon`, `WaitForShutdownSignal`, `ValidateEnvironment` and
//!   `ValidateConfiguration`: the daemon boot, signal wait and preflight checks.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one step.

pub mod RunDaemon;

pub mod WaitForShutdownSignal;

pub mod ValidateEnvironment;

pub mod ValidateConfiguration;

//! # LibraryAir::Binary::Support: private daemon and CLI helpers
//!
//! ## Contract
//!
//! - Declares `Address`, `Cli`, `Daemon`, `Log`, `Logging`, `MetricsExport`
//!   and `State`: the private helpers behind the binary entry point.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helpers.

pub(super) mod Address;

pub(super) mod Cli;

pub(super) mod Daemon;

pub(super) mod Log;

pub(super) mod Logging;

pub(super) mod MetricsExport;

pub(super) mod State;

//! # LibraryAir::Binary::Support: private daemon and CLI helpers
//!
//! ## Contract
//!
//! - Declares `Address`, `CLI`, `Daemon`, `Log`, `Logging`, `MetricsExport` and
//!   `State`: the private helpers behind the binary entry point.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helpers.

#[path = "Support/Address.rs"]
pub(super) mod Address;

#[path = "Support/CLI.rs"]
pub(super) mod CLI;

#[path = "Support/Daemon.rs"]
pub(super) mod Daemon;

#[path = "Support/Log.rs"]
pub(super) mod Log;

#[path = "Support/Logging.rs"]
pub(super) mod Logging;

#[path = "Support/MetricsExport.rs"]
pub(super) mod MetricsExport;

#[path = "Support/State.rs"]
pub(super) mod State;

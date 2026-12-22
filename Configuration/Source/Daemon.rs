//! # LibraryAir::Daemon: the daemon subsystem
//!
//! ## Contract
//!
//! - `DaemonManager`, `DaemonStatus`, `ExitCode`, `Platform`, `PlatformInfo`:
//!   the five children this module declares.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DaemonManager` owns the PID
//!   file, the service files and the shutdown flag, `DaemonStatus` owns the
//!   status snapshot, `ExitCode` owns process exit codes, `Platform` owns the
//!   platform set and `PlatformInfo` owns the platform facts.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DaemonManager;

pub mod DaemonStatus;

pub mod ExitCode;

pub mod Platform;

pub mod PlatformInfo;

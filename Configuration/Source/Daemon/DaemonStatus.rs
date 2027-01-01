//! # Daemon::DaemonStatus: whether the daemon is up
//!
//! ## Contract
//!
//! - `DaemonStatus`: snapshot of the daemon's liveness and identity:
//!   `IsRunning`, `PIDFileExists`, `PID`, `Platform`, `ServiceName`,
//!   `ShutdownRequested`.
//! - `StatusDescription(&self) -> String`: one line naming the state: running
//!   with its PID, a stale PID file, or not running.
//! - `MUST NOT` read `PIDFileExists` as "the process is alive": `IsRunning` is
//!   a separate flag and `PID` is optional (mechanism: struct fields).
//!
//! ## Limits
//!
//! - Carries no detection logic; `DaemonManager::GetStatus` fills the fields
//!   and owns the PID-file checks.
//! - When `IsRunning` is set but `PID` is `None`, `StatusDescription` reports
//!   `Running (PID: 0)`.

pub mod StatusDescription;

/// Snapshot of the daemon's liveness and service identity.
#[derive(Debug, Clone)]
pub struct DaemonDaemonStatus {
	/// Whether the manager holds the daemon lock.
	pub IsRunning: bool,

	/// Whether a PID file is present on disk.
	pub PIDFileExists: bool,

	/// PID read from the PID file, when it parses.
	pub PID: Option<u32>,

	/// Platform the daemon runs on.
	pub Platform: Platform,

	/// Name of the system service, `Air-daemon`.
	pub ServiceName: String,

	/// Whether a graceful shutdown has been requested.
	pub ShutdownRequested: bool,
}

use crate::Daemon::Platform::DaemonPlatformEnum as Platform;

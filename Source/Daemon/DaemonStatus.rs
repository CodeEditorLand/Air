//! # Daemon::DaemonStatus: whether the daemon is up
//!
//! ## What this is
//!
//! Whether it is running, whether a pid file exists, the pid when one is known,
//! and the platform and service it belongs to.
//!
//! ## What it refuses
//!
//! - A pid claim without evidence: `Pid` is optional and `PidFileExists` is a
//!   separate field, so "a pid file exists" is never read as "the process is
//!   alive".

use crate::Daemon::Platform::Enum as Platform;

/// Daemon status information
#[derive(Debug, Clone)]
pub struct DaemonStatus {
	pub IsRunning:bool,

	pub PidFileExists:bool,

	pub Pid:Option<u32>,

	pub Platform:Platform,

	pub ServiceName:String,

	pub ShutdownRequested:bool,
}

impl DaemonStatus {
	/// Get human-readable status description
	pub fn status_description(&self) -> String {
		if self.IsRunning {
			format!("Running (PID: {})", self.Pid.unwrap_or(0))
		} else if self.PidFileExists {
			"Stale PID file exists".to_string()
		} else {
			"Not running".to_string()
		}
	}
}

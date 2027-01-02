//! # Daemon::DaemonStatus::StatusDescription: describe the state as running with its PID, a stale PID file, or not running

impl DaemonDaemonStatus {
	/// Describe the state as running with its PID, a stale PID file, or not
	/// running.
	pub fn StatusDescription(&self) -> String {
		if self.IsRunning {
			format!("Running (PID: {})", self.PID.unwrap_or(0))
		} else if self.PIDFileExists {
			"Stale PID file exists".to_string()
		} else {
			"Not running".to_string()
		}
	}
}

use crate::Daemon::{
	DaemonStatus::DaemonDaemonStatus,
	Platform::DaemonPlatformEnum as Platform,
};

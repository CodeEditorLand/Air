use crate::Daemon::Platform::Enum as Platform;
use crate::Daemon::DaemonStatus::Struct;

impl Struct {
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

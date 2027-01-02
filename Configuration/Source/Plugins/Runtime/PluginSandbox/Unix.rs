//! # LibraryAir::Plugins::Runtime::PluginSandbox::Unix: Unix process-group guard for a sandboxed plugin child
//!
//! Unix process-group guard for a sandboxed plugin child.
//!
//! `Prepare::Fn` sets `Process_Group` on the `Hosted::Process::Specification`,
//! so the Hosted command builder starts the child with `process_group(0)` and
//! its process group id equals its pid. `Terminate` sends `SIGKILL` to the
//! negated pid, which reaches the child and every descendant that did not
//! create a new session or process group of its own.

use crate::{AirError, Result};

/// Process-group token for a sandboxed plugin child on Unix.
pub struct PluginSandboxUnix {
	/// Process id of the direct child, which is also its process group id.
	pub pid: i32,
}

impl PluginSandboxUnix {
	/// Kill the child's process group with `SIGKILL`.
	///
	/// A process group that is already gone (`ESRCH`) is treated as success.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when `kill` fails for any other reason.
	pub fn Terminate(&self) -> Result<()> {
		let PID = self.pid;

		if PID <= 0 {
			return Ok(());
		}

		let Status = unsafe { libc::kill(-PID, libc::SIGKILL) };

		if Status != 0 {
			let Error = std::io::Error::last_os_error();

			if Error.raw_os_error() == Some(libc::ESRCH) {
				return Ok(());
			}

			return Err(AirError::Plugin(format!(
				"Sandbox could not terminate plugin process group {}: {}",
				PID, Error
			)));
		}

		Ok(())
	}
}

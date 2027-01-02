//! # LibraryAir::Daemon::DaemonManager::New::Acquire::ValidateProcess: check whether `pid` names a live Air process through the shared process identity owner
//!
//! ## Contract
//!
//! - `ValidateProcess(pid: u32) -> bool`: returns `false` immediately for PID
//!   `0` and for the current process PID, then rejects a PID that
//!   `Hosted::Platform::Process::Native::Is_Alive::Fn(pid)` reports dead, then
//!   reads `Hosted::Platform::Process::Native::Observe::Fn(pid)` and returns
//!   `true` only when the readable process image or command line contains `Air`
//!   or `daemon` (the same conservative substring check as the former probe).
//! - A dead PID, a foreign image, or an identity whose readable fields do not
//!   match returns `false`; an unreadable/failed observation returns `false`.
//!   Windows/Linux obtain identity without spawning a child; other Unix
//!   platforms use the Hosted owner's documented `ps` fallback.
//!
//! ## Limits
//!
//! - Identity is only as readable as `Observe`: protected processes or
//!   processes whose image and command line are both unreadable return `false`.
//! - Matching is case-sensitive (`Air` or `daemon`) to preserve the historical
//!   predicate; a reused PID running another program reads as not running.

impl DaemonDaemonManager {
	/// Check whether `pid` names a live process whose readable image or command
	/// line contains `Air` or `daemon`.
	///
	/// PID `0`, the current process, a dead PID, a foreign image and an
	/// unreadable identity all return `false`.
	pub fn ValidateProcess(pid: u32) -> bool {
		if pid == 0 || pid == std::process::id() {
			return false;
		}

		if !Hosted::Platform::Process::Native::Is_Alive::Fn(pid) {
			return false;
		}

		let Observed = Hosted::Platform::Process::Native::Observe::Fn(pid);

		let Image_Matches = Observed
			.Image
			.as_deref()
			.map(|Text| Text.contains("Air") || Text.contains("daemon"))
			.unwrap_or(false);

		let Command_Matches = Observed
			.Command_Line
			.as_deref()
			.map(|Text| Text.contains("Air") || Text.contains("daemon"))
			.unwrap_or(false);

		Image_Matches || Command_Matches
	}
}

use crate::Daemon::DaemonManager::DaemonDaemonManager;

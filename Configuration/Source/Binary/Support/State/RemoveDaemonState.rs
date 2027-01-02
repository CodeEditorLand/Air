//! # LibraryAir::Binary::State::RemoveDaemonState: remove the daemon runtime state file on shutdown; missing files are ignored

/// Remove the daemon runtime state file on shutdown; missing files are
/// ignored.
pub(crate) fn Fn() {
	if let Some(Path) = DaemonStateFilePath() {
		let _ = std::fs::remove_file(Path);
	}
}

use crate::*;
use super::DaemonStateFilePath::Fn as DaemonStateFilePath;

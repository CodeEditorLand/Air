//! # LibraryAir::Binary::State::ReadDaemonState: read and parse the daemon state file, returning `None` when it is missing or malformed

/// Read and parse the daemon state file, returning `None` when it is missing
/// or malformed.
pub(crate) fn Fn() -> Option<serde_json::Value> {
	let Path = DaemonStateFilePath()?;

	let Content = std::fs::read_to_string(&Path).ok()?;

	serde_json::from_str(&Content).ok()
}

use crate::*;
use super::DaemonStateFilePath::Fn as DaemonStateFilePath;

//! # LibraryAir::Binary::State::DaemonStateFilePath: path of the daemon runtime state file, `<config_dir>/Air/daemon-state.json`

/// Path of the daemon runtime state file, `<config_dir>/Air/daemon-state.json`.
pub(crate) fn Fn() -> Option<PathBuf> {
	dirs::config_dir()
		.map(|Directory| Directory.join("Air").join("daemon-state.json"))
}

use crate::*;

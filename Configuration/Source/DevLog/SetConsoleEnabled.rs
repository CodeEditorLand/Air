//! # LibraryAir::DevLog::SetConsoleEnabled: update the live console gate from `Logging.ConsoleEnabled`

/// Update the live console gate from `Logging.ConsoleEnabled`.
pub fn Fn(enabled: bool) {
	super::ConsoleEnabledState::Const.store(enabled, Ordering::Release);
}

use std::sync::atomic::Ordering;

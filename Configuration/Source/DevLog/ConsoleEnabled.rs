//! # LibraryAir::DevLog::ConsoleEnabled: whether `dev_log!` may write to the console

/// Whether `dev_log!` may write to the console.
pub fn Fn() -> bool {
	super::ConsoleEnabledState::Const.load(Ordering::Acquire)
}

use std::sync::atomic::Ordering;

use std::sync::atomic::Ordering;

/// Update the live console gate from `Logging.ConsoleEnabled`.
pub fn Fn(enabled:bool) {
	super::ConsoleEnabledState::Const.store(enabled, Ordering::Release);
}

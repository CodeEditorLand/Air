//! # LibraryAir::Plugins::Runtime::PluginSandbox::Policy::Timeout: convert a timeout in seconds to a wall-clock `Duration`; `None` stays unbounded

use std::time::Duration;

/// Convert a timeout in seconds to a wall-clock `Duration`; `None` stays
/// unbounded.
pub fn Fn(TimeoutSecs: Option<u64>) -> Option<Duration> {
	TimeoutSecs.map(Duration::from_secs)
}

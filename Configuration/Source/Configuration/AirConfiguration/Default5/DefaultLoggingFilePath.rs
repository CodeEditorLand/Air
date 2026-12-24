use serde::{Deserialize, Serialize};

/// Returns the default log file path.
pub(crate) fn Fn() -> Option<String> {
	Some("~/.Air/logs/Air.log".to_string())
}

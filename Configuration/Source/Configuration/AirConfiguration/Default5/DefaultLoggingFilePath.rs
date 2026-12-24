use serde::{Deserialize, Serialize};

/// Returns the default log file path.
fn Fn() -> Option<String> {
	Some("~/.Air/logs/Air.log".to_string())
}

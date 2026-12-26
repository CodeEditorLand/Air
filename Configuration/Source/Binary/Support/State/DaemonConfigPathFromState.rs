/// Return the configuration path recorded by the running daemon, if any.
pub(crate) fn Fn() -> Option<String> {

	ReadDaemonState().and_then(|State| {
		State
			.get("config_path")
			.and_then(|Value| Value.as_str())
			.map(|Value| Value.trim().to_string())
			.filter(|Value| !Value.is_empty())
	})
}

use crate::*;

use super::ReadDaemonState::Fn as ReadDaemonState;

//! # LibraryAir::Binary::State::DaemonConfigPathFromState: return the configuration path recorded by the running daemon, if any

/// Return the configuration path recorded by the running daemon, if any.
pub(crate) fn Fn() -> Option<String> {
	ReadDaemonState().and_then(|State| {
		A!(State |> Key("config_path") |> Texted)
			.map(|Value| Value.trim().to_string())
			.filter(|Value| !Value.is_empty())
	})
}

use crate::*;
use super::ReadDaemonState::Fn as ReadDaemonState;

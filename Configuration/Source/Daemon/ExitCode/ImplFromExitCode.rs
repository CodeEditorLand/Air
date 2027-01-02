//! # Daemon::ExitCode::ImplFromExitCode: `From<ExitCode>` for `i32`

impl From<ExitCode> for i32 {
	fn from(code: ExitCode) -> i32 { code as i32 }
}

use crate::Daemon::ExitCode::{DaemonExitCode, DaemonExitCode as ExitCode};

impl From<ExitCode> for i32 {
	fn from(code:ExitCode) -> i32 { code as i32 }
}

use crate::Daemon::ExitCode::Enum;
use crate::Daemon::ExitCode::Enum as ExitCode;

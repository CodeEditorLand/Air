//! # LibraryAir::Binary::CLI::AttemptDaemonConnection: attempt to connect to the running daemon with 3 retries and a 500 ms initial delay

/// Attempt to connect to the running daemon with 3 retries and a 500 ms
/// initial delay.
pub(crate) async fn Fn() -> Result<(), String> {
	// Default: 3 retries with 500ms initial delay
	AttemptDaemonConnectionWithRetry(3, 500).await
}

use crate::*;
use super::AttemptDaemonConnectionWithRetry::Fn as AttemptDaemonConnectionWithRetry;

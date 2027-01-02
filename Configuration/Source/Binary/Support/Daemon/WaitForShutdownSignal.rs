//! # LibraryAir::Binary::Daemon::WaitForShutdownSignal: shutdown signal handler for graceful termination

/// Shutdown signal handler for graceful termination
///
/// Waits for either Ctrl+C (SIGINT) or SIGTERM signals to initiate graceful
/// shutdown, and then initiates the shutdown sequence. It has no wall-clock
/// deadline: the wait ends when a signal arrives or a handler cannot be
/// installed; a failed installation ends that arm rather than starting a timer.
///
/// # FUTURE Enhancements
/// - Add configurable shutdown timeout (currently infinite)
/// - Implement signal handling for SIGHUP (reload config)
/// - Add Windows-specific signal handling beyond Ctrl+C
/// - Implement graceful timeout with pending operation completion
pub(crate) async fn Fn() {
	dev_log!("lifecycle", "[Shutdown] Waiting for termination signal...");

	let ctrl_c = async {
		match signal::ctrl_c().await {
			Ok(()) => {
				dev_log!("lifecycle", "[Shutdown] Received Ctrl+C signal")
			},

			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: [Shutdown] Failed to install Ctrl+C handler: {}",
					e
				)
			},
		}
	};

	#[cfg(unix)]
	let terminate = async {
		match signal::unix::signal(signal::unix::SignalKind::terminate()) {
			Ok(mut sig) => {
				sig.recv().await;

				dev_log!("lifecycle", "[Shutdown] Received SIGTERM signal");
			},

			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: [Shutdown] Failed to install signal handler: {}",
					e
				)
			},
		}
	};

	#[cfg(not(unix))]
	let terminate = std::future::pending::<()>();

	tokio::select! {

		_ = ctrl_c => {},

		_ = terminate => {},
	}

	dev_log!(
		"lifecycle",
		"[Shutdown] Signal received, initiating graceful shutdown"
	);
}

use LibraryAir::dev_log;

use crate::*;

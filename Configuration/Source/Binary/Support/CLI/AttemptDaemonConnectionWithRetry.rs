//! # LibraryAir::Binary::CLI::AttemptDaemonConnectionWithRetry: attempt to connect to the running daemon with retry logic

/// Attempt to connect to the running daemon with retry logic.
///
/// Creates a TCP connection to the address resolved by
/// `ResolveDaemonAddress` with a 5 s timeout per attempt, retrying up to
/// `max_retries` times with exponential backoff starting at
/// `initial_delay_ms`.
///
/// # Errors
///
/// Returns an error string after `max_retries + 1` failed or timed-out
/// attempts.
pub(crate) async fn Fn(
	max_retries: usize,

	initial_delay_ms: u64,
) -> Result<(), String> {
	let mut attempt = 0;

	let mut delay_ms = initial_delay_ms;

	let BindAddress = ResolveDaemonAddress().await;

	loop {
		attempt += 1;

		dev_log!(
			"lifecycle",
			"[DaemonConnection] Attempt {} of {}",
			attempt,
			max_retries + 1
		);

		// Timeout: 5 seconds per attempt
		let connection_result = timeout(Duration::from_secs(5), async {
			TcpStream::connect(BindAddress.as_str()).await
		})
		.await;

		match connection_result {
			Ok(Ok(_stream)) => {
				dev_log!(
					"lifecycle",
					"[DaemonConnection] Connected successfully on attempt {}",
					attempt
				);

				return Ok(());
			},

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",
					"[DaemonConnection] Attempt {} failed: {}",
					attempt,
					e
				);
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"[DaemonConnection] Attempt {} timed out",
					attempt
				);
			},
		}

		// Check if we've exhausted retries
		if attempt > max_retries {
			break;
		}

		// Exponential backoff: wait before next retry
		dev_log!(
			"lifecycle",
			"[DaemonConnection] Waiting {}ms before retry...",
			delay_ms
		);

		tokio::time::sleep(Duration::from_millis(delay_ms)).await;

		delay_ms = delay_ms * 2; // Double the delay for next attempt
	}

	use tokio::{
		net::TcpStream,
		time::{Duration, timeout},
	};

	Err(format!("Failed to connect after {} attempts", max_retries + 1))
}

use LibraryAir::dev_log;

use crate::{
	Support::Address::ResolveDaemonAddress::Fn as ResolveDaemonAddress,
	*,
};

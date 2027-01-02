//! # LibraryAir::Downloader::RateLimit::Consume::Consume: wait until `bytes` tokens are available, then consume them

impl DownloaderRateLimit {
	/// Wait until `bytes` tokens are available, then consume them.
	/// Polls at most every 100 ms so Tokio's timer wheel stays responsive.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is part of the call site.
	pub async fn consume(&mut self, bytes: u64) -> Result<()> {
		let bytes_needed = bytes as f64;

		loop {
			self.refill();

			if self.tokens >= bytes_needed {
				self.tokens -= bytes_needed;

				return Ok(());
			}

			tokio::time::sleep(Duration::from_secs_f64(
				((bytes_needed - self.tokens) / self.refill_rate).min(0.1),
			))
			.await;
		}
	}
}

use std::time::Duration;

use crate::{Downloader::RateLimit::DownloaderRateLimit, Result};

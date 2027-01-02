//! # LibraryAir::Downloader::RateLimit::Consume::SetRate: adjust the sustained rate

impl DownloaderRateLimit {
	/// Adjust the sustained rate. Burst capacity is reset to 5× the new rate.
	pub fn SetRate(&mut self, bytes_per_sec: u64) {
		self.refill_rate = bytes_per_sec as f64;

		self.capacity = self.refill_rate * 5.0;
	}
}

use std::time::Duration;

use crate::{Downloader::RateLimit::DownloaderRateLimit, Result};

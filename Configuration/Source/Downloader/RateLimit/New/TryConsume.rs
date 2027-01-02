//! # LibraryAir::Downloader::RateLimit::New::TryConsume: refill, then take up to `bytes` tokens immediately and return how many were taken

impl DownloaderRateLimit {
	/// Refill, then take up to `bytes` tokens immediately and return how many
	/// were taken. Never blocks; the caller decides what to do with the
	/// remaining deficit.
	pub fn TryConsume(&mut self, bytes: u64) -> u64 {
		self.refill();

		let bytes = bytes as f64;

		if self.tokens >= bytes {
			self.tokens -= bytes;

			bytes as u64
		} else {
			let available = self.tokens;

			self.tokens = 0.0;

			available as u64
		}
	}
}

use std::time::Duration;

use crate::{Downloader::RateLimit::DownloaderRateLimit, Result};

//! # LibraryAir::Downloader::RateLimit::New::Refill: replenish tokens from elapsed clock uptime, capped at `capacity`

impl DownloaderRateLimit {
	/// Replenish tokens from elapsed clock uptime, capped at `capacity`.
	/// `TryConsume` and `consume` call this themselves.
	pub fn refill(&mut self) {
		let Now = self.Clock.Uptime();

		let elapsed = Now.saturating_sub(self.last_refill).as_secs_f64();

		if elapsed > 0.0 {
			self.tokens =
				(self.tokens + elapsed * self.refill_rate).min(self.capacity);

			self.last_refill = Now;
		}
	}
}

use std::time::Duration;

use Hosted::Time::Clock as _;

use crate::{Downloader::RateLimit::DownloaderRateLimit, Result};

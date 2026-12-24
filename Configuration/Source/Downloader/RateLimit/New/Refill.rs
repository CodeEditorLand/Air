impl Struct {
	/// Replenish tokens from elapsed wall time, capped at `capacity`.
	/// `TryConsume` and `consume` call this themselves.
	pub fn refill(&mut self) {
		let elapsed = self.last_refill.elapsed().as_secs_f64();

		if elapsed > 0.0 {
			self.tokens =
				(self.tokens + elapsed * self.refill_rate).min(self.capacity);

			self.last_refill = Instant::now();
		}
	}
}

use std::time::{Duration, Instant};
use crate::Result;
use crate::Downloader::RateLimit::Struct;

impl Struct {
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

use Hosted::Time::Clock as _;

use std::time::Duration;

use crate::{Downloader::RateLimit::Struct, Result};

//! # Security::TokenBucket::Refill: add tokens for the time elapsed since the last refill, capped at `capacity`

impl SecurityTokenBucket {
	/// Add tokens for the time elapsed since the last refill, capped at
	/// `capacity`.
	pub(crate) fn refill(&mut self) {
		let now = self.Clock.Uptime();

		let elapsed = now.saturating_sub(self.last_refill).as_secs_f64();

		self.tokens =
			(self.tokens + elapsed * self.refill_rate).min(self.capacity);

		self.last_refill = now;
	}
}

use Hosted::Time::Clock as _;

use crate::Security::TokenBucket::SecurityTokenBucket;

impl Struct {

	/// Add tokens for the time elapsed since the last refill, capped at
	/// `capacity`.
	pub(crate) fn refill(&mut self) {
		let now = std::time::Instant::now();

		let elapsed = now.duration_since(self.last_refill).as_secs_f64();

		self.tokens =
			(self.tokens + elapsed * self.refill_rate).min(self.capacity);

		self.last_refill = now;
	}
}

use crate::Security::TokenBucket::Struct;

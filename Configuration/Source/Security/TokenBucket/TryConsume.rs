//! # Security::TokenBucket::TryConsume: refill and consume `<tokens>`, returning whether the debit succeeded

impl SecurityTokenBucket {
	/// Refill and consume `<tokens>`, returning whether the debit succeeded.
	pub(crate) fn TryConsume(&mut self, tokens: f64) -> bool {
		self.refill();

		if self.tokens >= tokens {
			self.tokens -= tokens;

			true
		} else {
			false
		}
	}
}

use crate::Security::TokenBucket::SecurityTokenBucket;

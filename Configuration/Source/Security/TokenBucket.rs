//! # Security::TokenBucket: the allowance behind a rate limit
//!
//! ## Contract
//!
//! - `new(capacity, refill_rate) -> Self`: creates a bucket that starts full at
//!   `<capacity>` and refills at `<refill_rate>` tokens per second.
//! - `refill()`: adds `elapsed_seconds * refill_rate` tokens, clamped to
//!   `capacity`, and advances the refill clock.
//! - `TryConsume(tokens) -> bool`: refills, then debits `<tokens>` and returns
//!   `true` when enough tokens remain; returns `false` without debiting when
//!   fewer than `<tokens>` remain (mechanism: `if` on `tokens >=`).
//! - `MUST` refill continuously over elapsed time rather than resetting on a
//!   boundary, so a client that paces itself is not punished for an earlier
//!   burst.
//!
//! ## Limits
//!
//! - Does not validate `capacity`, `refill_rate` or `tokens`; negative or
//!   non-finite values are accepted and stored as-is.
//! - Not synchronized: a bucket is mutated only through `&mut self`.
//! - Does not guarantee monotonic system time; `duration_since` panics if the
//!   clock jumps backwards.

/// Rate limit bucket using the token bucket algorithm.
#[derive(Debug, Clone)]
pub(crate) struct TokenBucket {

	/// Tokens currently available for consumption.
	pub(crate) tokens:f64,

	/// Maximum number of tokens the bucket can hold.
	pub(crate) capacity:f64,

	/// Tokens added per second.
	pub(crate) refill_rate:f64,

	/// Instant at which `tokens` was last refilled.
	pub(crate) last_refill:std::time::Instant,
}

impl TokenBucket {

	/// Create a full bucket with `<capacity>` tokens and `<refill_rate>` per
	/// second.
	pub(crate) fn new(capacity:f64, refill_rate:f64) -> Self {
		Self {
			capacity,

			last_refill:std::time::Instant::now(),

			refill_rate,

			tokens:capacity,
		}
	}

	/// Add tokens for the time elapsed since the last refill, capped at
	/// `capacity`.
	pub(crate) fn refill(&mut self) {
		let now = std::time::Instant::now();

		let elapsed = now.duration_since(self.last_refill).as_secs_f64();

		self.tokens =
			(self.tokens + elapsed * self.refill_rate).min(self.capacity);

		self.last_refill = now;
	}

	/// Refill and consume `<tokens>`, returning whether the debit succeeded.
	pub(crate) fn TryConsume(&mut self, tokens:f64) -> bool {
		self.refill();

		if self.tokens >= tokens {
			self.tokens -= tokens;

			true
		} else {
			false
		}
	}
}

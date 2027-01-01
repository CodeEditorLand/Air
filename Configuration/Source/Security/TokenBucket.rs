//! # Security::TokenBucket: the allowance behind a rate limit
//!
//! ## Contract
//!
//! - `new(capacity, refill_rate) -> Self`: creates a bucket that starts full at
//!   `<capacity>` and refills at `<refill_rate>` tokens per second.
//! - `With_Clock(capacity, refill_rate, Clock) -> Self`: the same bucket over
//!   an injected `Hosted::Time::Clock`.
//! - `refill()`: adds `elapsed_seconds * refill_rate` tokens, clamped to
//!   `capacity`, and advances the refill clock using the injected clock's
//!   monotonic uptime.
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
//! - Elapsed time uses the monotonic `Clock::Uptime` reading, so a wall-clock
//!   jump never changes the refill amount.

#[path = "TokenBucket/New.rs"]
pub mod New;

#[path = "TokenBucket/Refill.rs"]
pub mod Refill;

#[path = "TokenBucket/TryConsume.rs"]
pub mod TryConsume;

/// Rate limit bucket using the token bucket algorithm.
#[derive(Clone)]
pub(crate) struct SecurityTokenBucket {
	/// Tokens currently available for consumption.
	pub(crate) tokens: f64,

	/// Maximum number of tokens the bucket can hold.
	pub(crate) capacity: f64,

	/// Tokens added per second.
	pub(crate) refill_rate: f64,

	/// Monotonic uptime at which `tokens` was last refilled.
	pub(crate) last_refill: std::time::Duration,

	/// Injected monotonic clock for refill elapsed time.
	Clock: std::sync::Arc<dyn Hosted::Time::Clock>,
}

impl std::fmt::Debug for SecurityTokenBucket {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("tokens", &self.tokens)
			.field("capacity", &self.capacity)
			.field("refill_rate", &self.refill_rate)
			.field("last_refill", &self.last_refill)
			.finish()
	}
}

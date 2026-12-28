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

#[path = "TokenBucket/New.rs"]
pub mod New;

#[path = "TokenBucket/Refill.rs"]
pub mod Refill;

#[path = "TokenBucket/TryConsume.rs"]
pub mod TryConsume;

/// Rate limit bucket using the token bucket algorithm.
#[derive(Debug, Clone)]
pub(crate) struct Struct {

	/// Tokens currently available for consumption.
	pub(crate) tokens:f64,

	/// Maximum number of tokens the bucket can hold.
	pub(crate) capacity:f64,

	/// Tokens added per second.
	pub(crate) refill_rate:f64,

	/// Instant at which `tokens` was last refilled.
	pub(crate) last_refill:std::time::Instant,
}

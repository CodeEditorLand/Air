//! # LibraryAir::Downloader::RateLimit: token-bucket bandwidth throttling
//!
//! ## Contract
//!
//! - `TokenBucket::new(<BytesPerSec>, <CapacityFactor>) -> TokenBucket`: a
//!   bucket starting full to `capacity_factor` seconds of `bytes_per_sec`.
//! - `TokenBucket::With_Clock(<BytesPerSec>, <CapacityFactor>, <Clock>) ->
//!   TokenBucket`: the same bucket over an injected `Hosted::Time::Clock`.
//! - `TokenBucket::refill(&mut self)`: adds `elapsed * refill_rate` tokens,
//!   capped at `capacity`, where elapsed is monotonic uptime from the clock.
//! - `TokenBucket::TryConsume(<Bytes>) -> u64`: refills, takes up to `<Bytes>`
//!   without blocking, returns how many tokens were taken.
//! - `TokenBucket::consume(<Bytes>) -> Result<()>`: waits until `<Bytes>`
//!   tokens exist, then consumes them.
//! - `TokenBucket::SetRate(<BytesPerSec>)`: changes the rate and resets
//!   capacity to 5 seconds of it.
//! - `MUST NOT` drop an over-limit request: `consume` parks the task until the
//!   bucket has enough tokens (mechanism: sleep loop in `consume`).
//!
//! ## Limits
//!
//! - No fairness or queue order among waiting tasks, and no cancellation other
//!   than dropping the future.
//! - `consume` returns `Result<()>` but never yields `Err`; it waits forever
//!   when `<Bytes>` exceeds the burst capacity.
//! - `SetRate` does not clamp the tokens already held; they are capped on the
//!   next `refill`.

pub mod New;

pub mod Consume;

#[cfg(test)]
mod Test {
	/// Refill advances with the injected clock's uptime and clamps at capacity.
	#[test]
	fn refill_follows_the_injected_clock() {
		let Clock = std::sync::Arc::new(Hosted::Time::Manual_Clock::New(0));

		let mut Bucket =
			super::DownloaderRateLimit::With_Clock(1000, 1.0, Clock.clone());

		assert_eq!(Bucket.TryConsume(1000), 1000);

		assert_eq!(Bucket.TryConsume(100), 0);

		Clock.Advance_Millis(500);

		assert_eq!(Bucket.TryConsume(600), 500);

		assert_eq!(Bucket.TryConsume(600), 0);
	}
}

/// Token-bucket rate limiter. Stores the bucket state; wrap in `Arc<RwLock<_>>`
/// to share across concurrent download tasks.
pub struct DownloaderRateLimit {
	/// Available tokens (bytes).
	tokens: f64,

	/// Burst capacity (bytes).
	capacity: f64,

	/// Bytes-per-second refill rate.
	refill_rate: f64,

	/// Monotonic uptime of the last refill from `Clock`.
	last_refill: Duration,

	/// Injected monotonic clock for refill elapsed time.
	Clock: Arc<dyn Hosted::Time::Clock>,
}

impl std::fmt::Debug for DownloaderRateLimit {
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

use std::{sync::Arc, time::Duration};

use crate::Result;

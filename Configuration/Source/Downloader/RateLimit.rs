//! # Air::Downloader::RateLimit: token-bucket bandwidth throttling
//!
//! ## Contract
//!
//! - `TokenBucket::new(<BytesPerSec>, <CapacityFactor>) -> TokenBucket`: a
//!   bucket starting full to `capacity_factor` seconds of `bytes_per_sec`.
//! - `TokenBucket::refill(&mut self)`: adds `elapsed * refill_rate` tokens,
//!   capped at `capacity`.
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

use std::time::{Duration, Instant};

use crate::Result;

/// Token-bucket rate limiter. Stores the bucket state; wrap in `Arc<RwLock<_>>`
/// to share across concurrent download tasks.
#[derive(Debug)]
pub struct TokenBucket {

	/// Available tokens (bytes).
	tokens:f64,

	/// Burst capacity (bytes).
	capacity:f64,

	/// Bytes-per-second refill rate.
	refill_rate:f64,

	/// Monotonic timestamp of the last refill.
	last_refill:Instant,
}

impl TokenBucket {

	/// Create a bucket with `bytes_per_sec` sustained throughput and
	/// a burst buffer of `capacity_factor` seconds' worth of tokens.
	pub fn new(bytes_per_sec:u64, capacity_factor:f64) -> Self {
		let refill_rate = bytes_per_sec as f64;

		let capacity = refill_rate * capacity_factor;

		Self {
			capacity,

			last_refill:Instant::now(),

			refill_rate,

			tokens:capacity,
		}
	}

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

	/// Refill, then take up to `bytes` tokens immediately and return how many
	/// were taken. Never blocks; the caller decides what to do with the
	/// remaining deficit.
	pub fn TryConsume(&mut self, bytes:u64) -> u64 {
		self.refill();

		let bytes = bytes as f64;

		if self.tokens >= bytes {
			self.tokens -= bytes;

			bytes as u64
		} else {
			let available = self.tokens;

			self.tokens = 0.0;

			available as u64
		}
	}

	/// Wait until `bytes` tokens are available, then consume them.
	/// Polls at most every 100 ms so Tokio's timer wheel stays responsive.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is part of the call site.
	pub async fn consume(&mut self, bytes:u64) -> Result<()> {
		let bytes_needed = bytes as f64;

		loop {
			self.refill();

			if self.tokens >= bytes_needed {
				self.tokens -= bytes_needed;

				return Ok(());
			}

			let wait_secs =
				((bytes_needed - self.tokens) / self.refill_rate).min(0.1);

			tokio::time::sleep(Duration::from_secs_f64(wait_secs)).await;
		}
	}

	/// Adjust the sustained rate. Burst capacity is reset to 5× the new rate.
	pub fn SetRate(&mut self, bytes_per_sec:u64) {
		self.refill_rate = bytes_per_sec as f64;

		self.capacity = self.refill_rate * 5.0;
	}
}

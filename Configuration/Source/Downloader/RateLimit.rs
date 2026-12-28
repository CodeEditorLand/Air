//! # LibraryAir::Downloader::RateLimit: token-bucket bandwidth throttling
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

pub mod New;

pub mod Consume;

/// Token-bucket rate limiter. Stores the bucket state; wrap in `Arc<RwLock<_>>`
/// to share across concurrent download tasks.
#[derive(Debug)]
pub struct Struct {

	/// Available tokens (bytes).
	tokens:f64,

	/// Burst capacity (bytes).
	capacity:f64,

	/// Bytes-per-second refill rate.
	refill_rate:f64,

	/// Monotonic timestamp of the last refill.
	last_refill:Instant,
}

use std::time::{Duration, Instant};

use crate::Result;

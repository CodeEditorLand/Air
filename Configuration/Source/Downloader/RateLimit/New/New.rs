impl Struct {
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
}

use std::time::{Duration, Instant};
use crate::Result;
use crate::Downloader::RateLimit::Struct;

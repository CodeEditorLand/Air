use std::time::{Duration, Instant};
use crate::Result;
use crate::Downloader::RateLimit::Struct;

impl Struct {
	/// Adjust the sustained rate. Burst capacity is reset to 5× the new rate.
	pub fn SetRate(&mut self, bytes_per_sec:u64) {
		self.refill_rate = bytes_per_sec as f64;

		self.capacity = self.refill_rate * 5.0;
	}
}

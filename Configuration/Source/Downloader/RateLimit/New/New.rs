//! # LibraryAir::Downloader::RateLimit::New::New: create a bucket with `bytes_per_sec` sustained throughput and a burst buffer of `capacity_factor` seconds' worth of tokens

impl DownloaderRateLimit {
	/// Create a bucket with `bytes_per_sec` sustained throughput and
	/// a burst buffer of `capacity_factor` seconds' worth of tokens.
	pub fn new(bytes_per_sec: u64, capacity_factor: f64) -> Self {
		Self::With_Clock(
			bytes_per_sec,
			capacity_factor,
			Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create a bucket over an injected monotonic clock.
	pub fn With_Clock(
		bytes_per_sec: u64,

		capacity_factor: f64,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		let refill_rate = bytes_per_sec as f64;

		let capacity = refill_rate * capacity_factor;

		let Now = Clock.Uptime();

		Self {
			capacity,

			Clock,

			last_refill: Now,

			refill_rate,

			tokens: capacity,
		}
	}
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Clock as _;

use crate::{Downloader::RateLimit::DownloaderRateLimit, Result};

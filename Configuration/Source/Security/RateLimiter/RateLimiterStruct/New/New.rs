//! # LibraryAir::Security::RateLimiter::RateLimiterStruct::New::New: create a rate limiter with empty bucket maps and a 300 s cleanup interval

impl RateLimiterRateLimiterStruct {
	/// Create a rate limiter with empty bucket maps and a 300 s cleanup
	/// interval.
	pub fn New(config: RateLimitConfig) -> Self {
		Self::With_Clock(config, Arc::new(Hosted::Time::System_Clock::New()))
	}

	/// Create a rate limiter over an injected monotonic clock.
	pub fn With_Clock(
		config: RateLimitConfig,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		// 5 minutes
		let cleanup_interval = Duration::from_secs(300);

		Self {
			cleanup_interval,

			client_buckets: Arc::new(BBTreeMap::new()),

			Clock,

			config,

			ip_buckets: Arc::new(BBTreeMap::new()),
		}
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		RateLimiter::RateLimiterStruct::RateLimiterRateLimiterStruct,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};

use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

impl Struct {
	/// Create a rate limiter with empty bucket maps and a 300 s cleanup
	/// interval.
	pub fn New(config:RateLimitConfig) -> Self {
		// 5 minutes
		let cleanup_interval = Duration::from_secs(300);

		Self {
			cleanup_interval,

			client_buckets:Arc::new(BBTreeMap::new()),

			config,

			ip_buckets:Arc::new(BBTreeMap::new()),
		}
	}
}

impl Struct {
	/// Remove buckets idle for at least `cleanup_interval` from both maps.
	pub async fn CleanupStaleBuckets(&self) {
		let now = std::time::Instant::now();

		PruneStale(&self.ip_buckets, now, self.cleanup_interval);

		PruneStale(&self.client_buckets, now, self.cleanup_interval);
	}
}

use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::PruneStale::Fn as PruneStale;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

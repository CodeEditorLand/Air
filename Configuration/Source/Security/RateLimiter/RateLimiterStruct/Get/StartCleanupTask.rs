use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::PruneStale::Fn as PruneStale;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

impl Struct {
	/// Spawn a task that prunes stale buckets every `cleanup_interval` and
	/// return its handle.
	pub fn StartCleanupTask(&self) -> tokio::task::JoinHandle<()> {
		let ip_buckets = self.ip_buckets.clone();

		let client_buckets = self.client_buckets.clone();

		let cleanup_interval = self.cleanup_interval;

		tokio::spawn(async move {
			let mut interval = tokio::time::interval(cleanup_interval);

			loop {
				interval.tick().await;

				let now = std::time::Instant::now();

				PruneStale(&ip_buckets, now, cleanup_interval);

				PruneStale(&client_buckets, now, cleanup_interval);
			}
		})
	}
}

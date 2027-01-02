//! # LibraryAir::Security::RateLimiter::RateLimiterStruct::Get::CleanupStaleBuckets: remove buckets idle for at least `cleanup_interval` from both maps

impl RateLimiterRateLimiterStruct {
	/// Remove buckets idle for at least `cleanup_interval` from both maps.
	pub async fn CleanupStaleBuckets(&self) {
		let now = self.Clock.Uptime();

		PruneStale(&self.ip_buckets, now, self.cleanup_interval);

		PruneStale(&self.client_buckets, now, self.cleanup_interval);
	}
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Clock as _;

use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		RateLimiter::{
			PruneStale::Fn as PruneStale,
			RateLimiterStruct::RateLimiterRateLimiterStruct,
		},
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};

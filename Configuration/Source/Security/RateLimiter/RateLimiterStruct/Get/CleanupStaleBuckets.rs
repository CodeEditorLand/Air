impl Struct {

	/// Remove buckets idle for at least `cleanup_interval` from both maps.
	pub async fn CleanupStaleBuckets(&self) {
		let now = self.Clock.Uptime();

		PruneStale(&self.ip_buckets, now, self.cleanup_interval);

		PruneStale(&self.client_buckets, now, self.cleanup_interval);
	}
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Clock as _;

use bbtree::BBTreeMap;

use crate::{
	Result,
	Security::{
		RateLimitConfig::Struct as RateLimitConfig,
		RateLimitStatus::Struct as RateLimitStatus,
		RateLimiter::{
			PruneStale::Fn as PruneStale,
			RateLimiterStruct::Struct,
		},
		TokenBucket::Struct as TokenBucket,
	},
};

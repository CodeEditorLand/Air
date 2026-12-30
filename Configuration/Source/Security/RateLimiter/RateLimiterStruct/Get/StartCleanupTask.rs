impl Struct {
	/// Spawn a task that prunes stale buckets every `cleanup_interval` and
	/// return its handle.
	pub fn StartCleanupTask(&self) -> tokio::task::JoinHandle<()> {
		let ip_buckets = self.ip_buckets.clone();

		let client_buckets = self.client_buckets.clone();

		let cleanup_interval = self.cleanup_interval;

		let Clock = self.Clock.clone();

		Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
			let mut interval = tokio::time::interval(cleanup_interval);

			loop {
				interval.tick().await;

				let now = Clock.Uptime();

				PruneStale(&ip_buckets, now, cleanup_interval);

				PruneStale(&client_buckets, now, cleanup_interval);
			}
		}).expect("Hosted::Execution spawn requires a Tokio runtime")
	}
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Clock as _;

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

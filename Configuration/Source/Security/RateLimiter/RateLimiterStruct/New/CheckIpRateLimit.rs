use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

impl Struct {
	/// Consume one token from the IP bucket and return whether it was
	/// available; inserts a full bucket when the IP is unseen, then consumes
	/// one token from it.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	pub async fn CheckIpRateLimit(&self, ip:&str) -> Result<bool> {
		let refill_rate = self.config.requests_per_second_ip as f64;

		let mut Allowed = false;

		let Inserted = self.ip_buckets.update_or_insert(
			ip.to_string(),
			TokenBucket::new(self.config.burst_capacity as f64, refill_rate),
			|_, Bucket, _| {
				Allowed = Bucket.TryConsume(1.0);
			},
		);

		if matches!(Inserted, Ok(None)) {
			let _ = self.ip_buckets.update_or_insert(
				ip.to_string(),
				TokenBucket::new(
					self.config.burst_capacity as f64,
					refill_rate,
				),
				|_, Bucket, _| {
					Allowed = Bucket.TryConsume(1.0);
				},
			);
		}

		Ok(Allowed)
	}
}

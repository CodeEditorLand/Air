//! # LibraryAir::Security::RateLimiter::RateLimiterStruct::New::CheckClientRateLimit: consume one token from the client bucket and return whether it was available; inserts a full bucket when the client is unseen, then consumes one token from it

impl RateLimiterRateLimiterStruct {
	/// Consume one token from the client bucket and return whether it was
	/// available; inserts a full bucket when the client is unseen, then
	/// consumes one token from it.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	pub async fn CheckClientRateLimit(&self, client_id: &str) -> Result<bool> {
		let refill_rate = self.config.requests_per_second_client as f64;

		let mut Allowed = false;

		let Inserted = self.client_buckets.update_or_insert(
			client_id.to_string(),
			TokenBucket::With_Clock(
				self.config.burst_capacity as f64,
				refill_rate,
				self.Clock.clone(),
			),
			|_, Bucket, _| {
				Allowed = Bucket.TryConsume(1.0);
			},
		);

		if matches!(Inserted, Ok(None)) {
			let _ = self.client_buckets.update_or_insert(
				client_id.to_string(),
				TokenBucket::With_Clock(
					self.config.burst_capacity as f64,
					refill_rate,
					self.Clock.clone(),
				),
				|_, Bucket, _| {
					Allowed = Bucket.TryConsume(1.0);
				},
			);
		}

		Ok(Allowed)
	}
}

use std::{sync::Arc, time::Duration};

use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		RateLimiter::RateLimiterStruct::RateLimiterRateLimiterStruct,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};

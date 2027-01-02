//! # LibraryAir::Security::RateLimiter::RateLimiterStruct::Get::GetClientStatus: return the client bucket status, or the config defaults when absent

impl RateLimiterRateLimiterStruct {
	/// Return the client bucket status, or the config defaults when absent.
	pub async fn GetClientStatus(&self, client_id: &str) -> RateLimitStatus {
		match self.client_buckets.read(client_id, |_, bucket| {
			RateLimitStatus {
				capacity: bucket.capacity as u32,

				refill_rate: bucket.refill_rate as u32,

				remaining_tokens: bucket.tokens as u32,
			}
		}) {
			Some(Status) => Status,

			None => {
				RateLimitStatus {
					capacity: self.config.burst_capacity,

					refill_rate: self.config.requests_per_second_client,

					remaining_tokens: self.config.burst_capacity,
				}
			},
		}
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

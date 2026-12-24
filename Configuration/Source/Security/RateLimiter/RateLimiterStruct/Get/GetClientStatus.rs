use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

impl Struct {
	/// Return the client bucket status, or the config defaults when absent.
	pub async fn GetClientStatus(&self, client_id:&str) -> RateLimitStatus {
		match self.client_buckets.read(client_id, |_, bucket| {
			RateLimitStatus {
				capacity:bucket.capacity as u32,

				refill_rate:bucket.refill_rate as u32,

				remaining_tokens:bucket.tokens as u32,
			}
		}) {
			Some(Status) => Status,

			None => {
				RateLimitStatus {
					capacity:self.config.burst_capacity,

					refill_rate:self.config.requests_per_second_client,

					remaining_tokens:self.config.burst_capacity,
				}
			},
		}
	}
}

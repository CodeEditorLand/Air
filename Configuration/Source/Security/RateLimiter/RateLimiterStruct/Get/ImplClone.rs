//! # LibraryAir::Security::RateLimiter::RateLimiterStruct::Get::ImplClone: clone shares the bucket maps and config with the original

impl Clone for RateLimiterRateLimiterStruct {
	/// Clone shares the bucket maps and config with the original.
	fn clone(&self) -> Self {
		Self {
			cleanup_interval: self.cleanup_interval,

			client_buckets: self.client_buckets.clone(),

			Clock: self.Clock.clone(),

			config: self.config.clone(),

			ip_buckets: self.ip_buckets.clone(),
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

impl Clone for Struct {

	/// Clone shares the bucket maps and config with the original.
	fn clone(&self) -> Self {
		Self {
			cleanup_interval:self.cleanup_interval,

			client_buckets:self.client_buckets.clone(),

			Clock:self.Clock.clone(),

			config:self.config.clone(),

			ip_buckets:self.ip_buckets.clone(),
		}
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::{
	Result,
	Security::{
		RateLimitConfig::Struct as RateLimitConfig,
		RateLimitStatus::Struct as RateLimitStatus,
		RateLimiter::RateLimiterStruct::Struct,
		TokenBucket::Struct as TokenBucket,
	},
};

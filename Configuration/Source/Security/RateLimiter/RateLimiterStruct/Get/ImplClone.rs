impl Clone for Struct {
	/// Clone shares the bucket maps and config with the original.
	fn clone(&self) -> Self {
		Self {
			cleanup_interval:self.cleanup_interval,

			client_buckets:self.client_buckets.clone(),

			config:self.config.clone(),

			ip_buckets:self.ip_buckets.clone(),
		}
	}
}

use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

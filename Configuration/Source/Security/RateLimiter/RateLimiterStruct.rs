//! # LibraryAir::Security::RateLimiter::RateLimiterStruct: rate limiter with per-IP and per-client tracking

#[path = "RateLimiterStruct/New.rs"]
pub mod New;

#[path = "RateLimiterStruct/Get.rs"]
pub mod Get;

/// Rate limiter with per-IP and per-client tracking.
pub struct RateLimiterRateLimiterStruct {
	/// Limits and bucket sizes.
	config: RateLimitConfig,

	/// Token buckets keyed by IP address.
	ip_buckets: Arc<BBTreeMap<String, TokenBucket>>,

	/// Token buckets keyed by client id.
	client_buckets: Arc<BBTreeMap<String, TokenBucket>>,

	/// Age after which an idle bucket is pruned; 300 s.
	cleanup_interval: Duration,

	/// Injected monotonic clock for bucket refills and stale pruning.
	Clock: Arc<dyn Hosted::Time::Clock>,
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};

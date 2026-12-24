use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;

#[path = "RateLimiterStruct/New.rs"]
pub mod New;

#[path = "RateLimiterStruct/Get.rs"]
pub mod Get;

/// Rate limiter with per-IP and per-client tracking.
pub struct Struct {
	/// Limits and bucket sizes.
	config:RateLimitConfig,

	/// Token buckets keyed by IP address.
	ip_buckets:Arc<BBTreeMap<String, TokenBucket>>,

	/// Token buckets keyed by client id.
	client_buckets:Arc<BBTreeMap<String, TokenBucket>>,

	/// Age after which an idle bucket is pruned; 300 s.
	cleanup_interval:Duration,
}

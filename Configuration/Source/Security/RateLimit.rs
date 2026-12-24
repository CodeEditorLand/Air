//! # LibraryAir::Security::RateLimit: rate limiting configuration and buckets
//!
//! Router for the rate-limit children; each child owns its contract.

#[path = "RateLimitConfig.rs"]
pub mod RateLimitConfig;

#[path = "TokenBucket.rs"]
pub(crate) mod TokenBucket;

#[path = "RateLimiter.rs"]
pub mod RateLimiter;

#[path = "RateLimitStatus.rs"]
pub mod RateLimitStatus;

//! # LibraryAir::Security::RateLimiter: per-IP and per-client buckets
//!
//! ## Contract
//!
//! - `New(<RateLimitConfig>) -> Self`: creates empty IP and client bucket maps
//!   with a 300 s cleanup interval over `Hosted::Time::System_Clock`.
//! - `With_Clock(<RateLimitConfig>, <Clock>) -> Self`: the same limiter over an
//!   injected `Hosted::Time::Clock`; bucket refills and stale pruning use its
//!   monotonic uptime.
//! - `CheckIPRateLimit(<IP>) -> Result<bool>` and
//!   `CheckClientRateLimit(<ClientID>) -> Result<bool>`: insert a full bucket
//!   when absent, consume one token and return whether it was available
//!   (mechanism: `Result`).
//! - `CheckRateLimit(<IP>, <ClientID>) -> Result<bool>`: checks both buckets
//!   and returns `ip_allowed && client_allowed`; both buckets are consumed even
//!   when the IP check denies.
//! - `GetIPStatus(<IP>) -> RateLimitStatus` and `GetClientStatus(<ClientID>) ->
//!   RateLimitStatus`: bucket values, or the config defaults when the bucket is
//!   absent.
//! - `CleanupStaleBuckets()`: removes buckets whose `last_refill` is at least
//!   the cleanup interval old according to the injected clock's uptime.
//! - `StartCleanupTask() -> JoinHandle<()>`: spawns a task that prunes both
//!   maps every cleanup interval using the shared clock.
//!
//! ## Limits
//!
//! - The IP and client maps are distinct, so their allowances are separate.
//! - `New` does not spawn cleanup; call `StartCleanupTask` or
//!   `CleanupStaleBuckets` to bound the maps.
//! - `GetIPStatus` and `GetClientStatus` truncate the bucket's `f64` capacity,
//!   refill rate and tokens to `u32`.

#[path = "RateLimiter/RateLimiterStruct.rs"]
pub mod RateLimiterStruct;

#[path = "RateLimiter/PruneStale.rs"]
pub mod PruneStale;

use std::{sync::Arc, time::Duration};


use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};

//! # LibraryAir::Security::RateLimiter: per-IP and per-client buckets
//!
//! ## Contract
//!
//! - `New(<RateLimitConfig>) -> Self`: creates empty IP and client bucket maps
//!   with a 300 s cleanup interval.
//! - `CheckIpRateLimit(<Ip>) -> Result<bool>` and
//!   `CheckClientRateLimit(<ClientID>) -> Result<bool>`: insert a full bucket
//!   when absent, consume one token and return whether it was available
//!   (mechanism: `Result`).
//! - `CheckRateLimit(<Ip>, <ClientID>) -> Result<bool>`: checks both buckets
//!   and returns `ip_allowed && client_allowed`; both buckets are consumed even
//!   when the IP check denies.
//! - `GetIpStatus(<Ip>) -> RateLimitStatus` and `GetClientStatus(<ClientID>) ->
//!   RateLimitStatus`: bucket values, or the config defaults when the bucket is
//!   absent.
//! - `CleanupStaleBuckets()`: removes buckets whose `last_refill` is at least
//!   the cleanup interval old.
//! - `StartCleanupTask() -> JoinHandle<()>`: spawns a task that prunes both
//!   maps every cleanup interval.
//!
//! ## Limits
//!
//! - The IP and client maps are distinct, so their allowances are separate.
//! - `New` does not spawn cleanup; call `StartCleanupTask` or
//!   `CleanupStaleBuckets` to bound the maps.
//! - `GetIpStatus` and `GetClientStatus` truncate the bucket's `f64` capacity,
//!   refill rate and tokens to `u32`.

#[path = "RateLimiter/RateLimiterStruct.rs"]
pub mod RateLimiterStruct;

#[path = "RateLimiter/PruneStale.rs"]
pub mod PruneStale;

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;

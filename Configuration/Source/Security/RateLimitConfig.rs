//! # LibraryAir::Security::RateLimitConfig: the limiter's thresholds
//!
//! ## Contract
//!
//! - `Struct { requests_per_second_ip, requests_per_second_client,
//!   burst_capacity, refill_interval_ms }`: serializable limiter settings with
//!   field names as serde keys.
//! - `Default::default() -> Self`: 100 requests/s per IP, 50 per client, burst
//!   200 and refill interval 100 ms.
//!
//! ## Limits
//!
//! - No value is validated; zero rates or burst are accepted.
//! - `refill_interval_ms` is not read by `RateLimiter`; `TokenBucket` refills
//!   continuously from elapsed time and the per-second rates.

#[path = "RateLimitConfig/ImplDefault.rs"]
pub mod ImplDefault;

/// Rate limiting configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfiguration {
	/// Requests per second per IP; default 100.
	pub requests_per_second_ip: u32,

	/// Requests per second per client; default 50.
	pub requests_per_second_client: u32,

	/// Burst capacity in tokens; default 200.
	pub burst_capacity: u32,

	/// Token refill interval in milliseconds; default 100 and not read by
	/// `RateLimiter`.
	pub refill_interval_ms: u64,
}

use serde::{Deserialize, Serialize};

//! # LibraryAir::Security::RateLimitStatus: how much allowance is left
//!
//! ## Contract
//!
//! - `Struct { remaining_tokens, capacity, refill_rate }`: serializable bucket
//!   snapshot with field names as serde keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `RateLimiter::GetIPStatus` and
//!   `RateLimiter::GetClientStatus` build it.
//! - Values are truncated to `u32` from the bucket's `f64` fields.

/// Rate limit status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityRateLimitStatus {
	/// Tokens currently available.
	pub remaining_tokens: u32,

	/// Bucket capacity.
	pub capacity: u32,

	/// Tokens added per second.
	pub refill_rate: u32,
}

use serde::{Deserialize, Serialize};

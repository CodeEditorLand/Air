//! # Security::RateLimitStatus: how much allowance is left
//!
//! ## What this is
//!
//! The remaining tokens in a bucket, its capacity and its refill rate.
//!
//! ## What it refuses
//!
//! - A bare verdict: the status reports the state rather than allow-or-deny, so
//!   a caller can explain a refusal with the numbers behind it.

use serde::{Deserialize, Serialize};

/// Rate limit status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub remaining_tokens:u32,

	pub capacity:u32,

	pub refill_rate:u32,
}

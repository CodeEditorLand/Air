//! # Air::Resilience::CircuitBreakerConfig: breaker thresholds
//!
//! ## What this is
//!
//! The serializable breaker configuration: failure threshold before tripping
//! (default 5), success threshold before closing (default 2) and recovery
//! timeout (default 60 s).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a config struct; the breaker owns
//!   enforcement.

use serde::{Deserialize, Serialize};

/// Circuit breaker configuration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CircuitBreakerConfig {
	/// Failure threshold before tripping
	pub FailureThreshold:u32,

	/// Success threshold before closing
	pub SuccessThreshold:u32,

	/// Timeout before attempting recovery (in seconds)
	pub TimeoutSecs:u64,
}

impl Default for CircuitBreakerConfig {
	fn default() -> Self {
		Self { FailureThreshold:5, SuccessThreshold:2, TimeoutSecs:60 }
	}
}

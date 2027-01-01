//! # LibraryAir::Resilience::CircuitBreakerConfig: breaker thresholds
//!
//! ## Contract
//!
//! - `CircuitBreakerConfig { FailureThreshold, SuccessThreshold, TimeoutSecs
//!   }`: serializable breaker thresholds with field names as serde keys.
//! - `Default::default() -> Self`: 5 failures to open, 2 successes to close, 60
//!   s recovery timeout.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CircuitBreaker` owns
//!   enforcement.
//! - Zero values are accepted by construction and rejected only by
//!   `CircuitBreaker::ValidateConfig`.

#[path = "CircuitBreakerConfig/ImplDefault.rs"]
pub mod ImplDefault;

/// Circuit breaker configuration.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CircuitBreakerConfiguration {
	/// Failure threshold before tripping; default 5.
	pub FailureThreshold: u32,

	/// Success threshold before closing; default 2.
	pub SuccessThreshold: u32,

	/// Timeout in seconds before attempting recovery; default 60.
	pub TimeoutSecs: u64,
}

use serde::{Deserialize, Serialize};

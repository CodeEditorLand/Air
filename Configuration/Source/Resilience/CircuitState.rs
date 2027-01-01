//! # LibraryAir::Resilience::CircuitState: circuit breaker states
//!
//! ## Contract
//!
//! - `Enum { Closed, Open, HalfOpen }`: serializable circuit state with the
//!   variant names as serde keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CircuitBreaker` owns
//!   transitions.

/// Circuit breaker states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResilienceCircuitState {

	/// Circuit is closed (normal operation).
	Closed,

	/// Circuit is open (failing fast).
	Open,

	/// Circuit is half-open (testing recovery).
	HalfOpen,
}

use serde::{Deserialize, Serialize};

//! # Air::Resilience::CircuitState: circuit breaker states
//!
//! ## What this is
//!
//! The three-state circuit model (`Closed`, `Open`, `HalfOpen`) used to
//! isolate failing services and test recovery.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the breaker owns transitions.

use serde::{Deserialize, Serialize};

/// Circuit breaker states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	/// Circuit is closed (normal operation)
	Closed,

	/// Circuit is open (failing fast)
	Open,

	/// Circuit is half-open (testing recovery)
	HalfOpen,
}

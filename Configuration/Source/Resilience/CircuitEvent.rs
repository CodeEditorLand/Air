//! # LibraryAir::Resilience::CircuitEvent: circuit transition event
//!
//! ## Contract
//!
//! - `Struct { name, FromState, ToState, timestamp, reason }`: serializable
//!   transition event with field names as serde keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CircuitBreaker::TransitionState`
//!   constructs and publishes it.
//! - `timestamp` is a `u64` from `crate::Utility::CurrentTimestamp`; no value
//!   is validated.

/// Circuit breaker event for metrics and telemetry subscribers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResilienceCircuitEvent {
	/// Circuit breaker name.
	pub name: String,

	/// State before the transition.
	pub FromState: CircuitState,

	/// State after the transition.
	pub ToState: CircuitState,

	/// Transition timestamp.
	pub timestamp: u64,

	/// Human-readable transition reason.
	pub reason: String,
}

use serde::{Deserialize, Serialize};

use crate::Resilience::CircuitState::ResilienceCircuitState as CircuitState;

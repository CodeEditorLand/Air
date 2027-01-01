//! # LibraryAir::Resilience::CircuitStatistics: breaker counters
//!
//! ## Contract
//!
//! - `CircuitStatistics { Name, State, Failures, Successes, StateTransitions,
//!   LastFailureTime }`: snapshot of breaker state and counters.
//! - Serializes `name`, `state`, `failures`, `successes` and
//!   `state_transitions`; `LastFailureTime` is skipped because it is a
//!   process-local monotonic uptime reading, not a wall timestamp.
//! - Deserialization requires all five serialized fields and refuses a map
//!   missing any of them (mechanism: `de::Error::missing_field`); unknown keys
//!   are ignored and `LastFailureTime` is set to `None`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CircuitBreaker::GetStatistics`
//!   fills it.
//! - A deserialized value cannot recover `LastFailureTime`.

#[path = "CircuitStatistics/ImplDeserialize.rs"]
pub mod ImplDeserialize;

/// Circuit breaker statistics for metrics export.
#[derive(Debug, Clone, Serialize)]
pub struct ResilienceCircuitStatistics {
	/// Circuit breaker name.
	pub Name: String,

	/// Current circuit state.
	pub State: CircuitState,

	/// Failure count.
	pub Failures: u32,

	/// Success count.
	pub Successes: u32,

	/// Number of state transitions.
	pub StateTransitions: u32,

	/// Monotonic uptime of the last failure; skipped during serialization.
	#[serde(skip_serializing)]
	pub LastFailureTime: Option<Duration>,
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Resilience::CircuitState::ResilienceCircuitState as CircuitState;

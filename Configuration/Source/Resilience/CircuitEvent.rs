//! # Air::Resilience::CircuitEvent: circuit transition event
//!
//! ## What this is
//!
//! The serializable event published on every circuit-breaker state transition
//! (name, from/to state, timestamp, reason) so subscribers such as Mountain
//! telemetry can react.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the breaker owns
//!   publishing transitions.

use serde::{Deserialize, Serialize};

use super::CircuitState::Enum as CircuitState;

/// Circuit breaker events for metrics and telemetry integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub FromState:CircuitState,

	pub ToState:CircuitState,

	pub timestamp:u64,

	pub reason:String,
}

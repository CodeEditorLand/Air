//! # LibraryAir::Resilience::CircuitBreaker::Transition::TransitionState: move to `NewState` when the transition is allowed, publishing an event and validating consistency; same-state is a no-op

impl ResilienceCircuitBreaker {
	/// Move to `NewState` when the transition is allowed, publishing an event
	/// and validating consistency; same-state is a no-op.
	///
	/// # Errors
	///
	/// Returns `Err` for an invalid transition or a failed `ValidateState`.
	pub async fn TransitionState(
		&self,

		NewState: CircuitState,

		reason: &str,
	) -> Result<(), String> {
		let CurrentState = self.GetState().await;

		if CurrentState == NewState {
			// No transition needed
			return Ok(());
		}

		// Validate the proposed transition
		match (CurrentState, NewState) {
			(CircuitState::Closed, CircuitState::Open)
			| (CircuitState::HalfOpen, CircuitState::Open) => {

				// Valid transitions
			},

			(CircuitState::Open, CircuitState::HalfOpen) => {

				// Valid transition through recovery
			},

			(CircuitState::HalfOpen, CircuitState::Closed) => {

				// Valid recovery transition
			},

			_ => {
				return Err(format!(
					"Invalid state transition from {:?} to {:?} for {}",
					CurrentState, NewState, self.Name
				));
			},
		}

		// Publish state transition event
		let event = CircuitEvent {
			FromState: CurrentState,

			ToState: NewState,

			name: self.Name.clone(),

			reason: reason.to_string(),

			timestamp: crate::Utility::CurrentTimestamp(),
		};

		let _ = self.EventTx.send(event);

		// Transition state
		*self.State.write().await = NewState;

		// Increment transition counter
		self.StateTransitionCounter.fetch_add(1, Ordering::Relaxed);

		dev_log!(
			"resilience",
			"[CircuitBreaker] State transition for {}: {:?} -> {:?} (reason: \
			 {})",
			self.Name,
			CurrentState,
			NewState,
			reason
		);

		// Validate new state consistency
		self.ValidateState().await.map_err(|e| {
			dev_log!(
				"resilience",
				"error: [CircuitBreaker] State validation failed after \
				 transition: {}",
				e
			);

			e
		})?;

		Ok(())
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::{Duration, Instant},
};

use tokio::sync::{RwLock, broadcast};

use crate::{
	Resilience::{
		CircuitBreaker::ResilienceCircuitBreaker,
		CircuitBreakerConfig::CircuitBreakerConfiguration as CircuitBreakerConfig,
		CircuitEvent::ResilienceCircuitEvent as CircuitEvent,
		CircuitState::ResilienceCircuitState as CircuitState,
		CircuitStatistics::ResilienceCircuitStatistics as CircuitStatistics,
	},
	dev_log,
};

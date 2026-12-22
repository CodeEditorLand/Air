//! # LibraryAir::Resilience::CircuitStatistics: breaker counters
//!
//! ## Contract
//!
//! - `CircuitStatistics { Name, State, Failures, Successes, StateTransitions,
//!   LastFailureTime }`: snapshot of breaker state and counters.
//! - Serializes `name`, `state`, `failures`, `successes` and
//!   `state_transitions`; `LastFailureTime` is skipped because `Instant` is not
//!   serializable.
//! - Deserialization requires all five serialized fields and refuses a map
//!   missing any of them (mechanism: `de::Error::missing_field`); unknown keys
//!   are ignored and `LastFailureTime` is set to `None`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CircuitBreaker::GetStatistics`
//!   fills it.
//! - A deserialized value cannot recover `LastFailureTime`.

use std::time::Instant;

use serde::{Deserialize, Serialize};

use super::CircuitState::Enum as CircuitState;

/// Circuit breaker statistics for metrics export.
#[derive(Debug, Clone, Serialize)]
pub struct CircuitStatistics {

	/// Circuit breaker name.
	pub Name:String,

	/// Current circuit state.
	pub State:CircuitState,

	/// Failure count.
	pub Failures:u32,

	/// Success count.
	pub Successes:u32,

	/// Number of state transitions.
	pub StateTransitions:u32,

	/// Instant of the last failure; skipped during serialization.
	#[serde(skip_serializing)]
	pub LastFailureTime:Option<Instant>,
}

impl<'de> Deserialize<'de> for CircuitStatistics {

	/// Deserialize the five serialized fields; unknown keys are ignored.
	fn deserialize<D>(Deserializer:D) -> std::result::Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>, {
		use serde::de::{self, Visitor};

		struct CircuitStatisticsVisitor;

		impl<'de> Visitor<'de> for CircuitStatisticsVisitor {
			type Value = CircuitStatistics;

			fn expecting(
				&self,

				formatter:&mut std::fmt::Formatter,
			) -> std::fmt::Result {
				formatter.write_str("struct CircuitStatistics")
			}

			fn visit_map<A>(
				self,

				mut Map:A,
			) -> std::result::Result<CircuitStatistics, A::Error>
			where
				A: de::MapAccess<'de>, {
				let mut Name = None;

				let mut State = None;

				let mut Failures = None;

				let mut Successes = None;

				let mut StateTransitions = None;

				while let Some(key) = Map.next_key::<String>()? {
					match key.as_str() {
						"name" => Name = Some(Map.next_value()?),

						"state" => State = Some(Map.next_value()?),

						"failures" => Failures = Some(Map.next_value()?),

						"successes" => Successes = Some(Map.next_value()?),

						"state_transitions" => {
							StateTransitions = Some(Map.next_value()?)
						},

						_ => {
							Map.next_value::<de::IgnoredAny>()?;
						},
					}
				}

				Ok(CircuitStatistics {
					Failures:Failures
						.ok_or_else(|| de::Error::missing_field("failures"))?,

					LastFailureTime:None,

					Name:Name
						.ok_or_else(|| de::Error::missing_field("name"))?,

					State:State
						.ok_or_else(|| de::Error::missing_field("state"))?,

					StateTransitions:StateTransitions.ok_or_else(|| {
						de::Error::missing_field("state_transitions")
					})?,

					Successes:Successes
						.ok_or_else(|| de::Error::missing_field("successes"))?,
				})
			}
		}

		Deserializer.deserialize_struct(
			"CircuitStatistics",

			{
				let Eliminated:&[&str] = &[
					"name",
					"state",
					"failures",
					"successes",
					"state_transitions",
				];

				Eliminated
			},

			CircuitStatisticsVisitor,
		)
	}
}

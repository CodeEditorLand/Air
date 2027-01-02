//! # LibraryAir::Resilience::CircuitStatistics::ImplDeserialize: deserialize the five serialized fields; unknown keys are ignored

impl<'de> Deserialize<'de> for ResilienceCircuitStatistics {
	/// Deserialize the five serialized fields; unknown keys are ignored.
	fn deserialize<D>(Deserializer: D) -> std::result::Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>, {
		struct CircuitStatisticsVisitor;

		impl<'de> Visitor<'de> for CircuitStatisticsVisitor {
			type Value = CircuitStatistics;

			fn expecting(
				&self,

				formatter: &mut std::fmt::Formatter,
			) -> std::fmt::Result {
				formatter.write_str("struct CircuitStatistics")
			}

			fn visit_map<A>(
				self,

				mut Map: A,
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
					Failures: Failures
						.ok_or_else(|| de::Error::missing_field("failures"))?,

					LastFailureTime: None,

					Name: Name
						.ok_or_else(|| de::Error::missing_field("name"))?,

					State: State
						.ok_or_else(|| de::Error::missing_field("state"))?,

					StateTransitions: StateTransitions.ok_or_else(|| {
						de::Error::missing_field("state_transitions")
					})?,

					Successes: Successes
						.ok_or_else(|| de::Error::missing_field("successes"))?,
				})
			}
		}

		use serde::de::{self, Visitor};

		Deserializer.deserialize_struct(
			"CircuitStatistics",
			{
				let Eliminated: &[&str] = &[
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

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Resilience::{
	CircuitState::ResilienceCircuitState as CircuitState,
	CircuitStatistics::{
		ResilienceCircuitStatistics,
		ResilienceCircuitStatistics as CircuitStatistics,
	},
};

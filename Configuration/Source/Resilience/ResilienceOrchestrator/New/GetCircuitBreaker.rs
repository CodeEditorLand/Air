impl Struct {

	/// Return the breaker for `service`, inserting one built from `config` when
	/// absent; the config is not validated.
	pub async fn GetCircuitBreaker(
		&self,

		service:&str,

		config:CircuitBreakerConfig,
	) -> Arc<CircuitBreaker> {
		let Candidate =
			Arc::new(CircuitBreaker::new(service.to_string(), config));

		let mut Chosen = Candidate.clone();

		let _ = self.circuit_breakers.update_or_insert(
			service.to_string(),

			Candidate,

			|_, Existing, _| {
				Chosen = Existing.clone();
			},
		);

		Chosen
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::{
	Resilience::{
		BulkheadConfig::Struct as BulkheadConfig,
		BulkheadExecutor::Struct as BulkheadExecutor,
		BulkheadStatistics::Struct as BulkheadStatistics,
		CircuitBreaker::Struct as CircuitBreaker,
		CircuitBreakerConfig::Struct as CircuitBreakerConfig,
		CircuitState::Enum as CircuitState,
		CircuitStatistics::Struct as CircuitStatistics,
		ResilienceOrchestrator::Struct,
		Retry::{
			ErrorClass::Enum as ErrorClass,
			RetryEvent::Struct as RetryEvent,
			RetryManager::Struct as RetryManager,
			RetryPolicy::Struct as RetryPolicy,
		},
		Timeout::Struct as TimeoutManager,
	},
	dev_log,
};

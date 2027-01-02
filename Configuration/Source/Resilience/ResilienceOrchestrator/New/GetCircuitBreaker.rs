//! # LibraryAir::Resilience::ResilienceOrchestrator::New::GetCircuitBreaker: return the breaker for `service`, inserting one built from `config` when absent; the config is not validated

impl ResilienceResilienceOrchestrator {
	/// Return the breaker for `service`, inserting one built from `config` when
	/// absent; the config is not validated.
	pub async fn GetCircuitBreaker(
		&self,

		service: &str,

		config: CircuitBreakerConfig,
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

use crate::{
	Resilience::{
		BulkheadConfig::BulkheadConfiguration as BulkheadConfig,
		BulkheadExecutor::ResilienceBulkheadExecutor as BulkheadExecutor,
		BulkheadStatistics::ResilienceBulkheadStatistics as BulkheadStatistics,
		CircuitBreaker::ResilienceCircuitBreaker as CircuitBreaker,
		CircuitBreakerConfig::CircuitBreakerConfiguration as CircuitBreakerConfig,
		CircuitState::ResilienceCircuitState as CircuitState,
		CircuitStatistics::ResilienceCircuitStatistics as CircuitStatistics,
		ResilienceOrchestrator::ResilienceResilienceOrchestrator,
		Retry::{
			ErrorClass::RetryErrorClass as ErrorClass,
			RetryEvent::RetryRetryEvent as RetryEvent,
			RetryManager::RetryRetryManager as RetryManager,
			RetryPolicy::RetryRetryPolicy as RetryPolicy,
		},
		Timeout::ResilienceTimeout as TimeoutManager,
	},
	dev_log,
};

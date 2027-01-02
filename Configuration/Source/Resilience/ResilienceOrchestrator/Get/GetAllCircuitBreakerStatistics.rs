//! # LibraryAir::Resilience::ResilienceOrchestrator::Get::GetAllCircuitBreakerStatistics: return statistics for every registered circuit breaker

impl ResilienceResilienceOrchestrator {
	/// Return statistics for every registered circuit breaker.
	pub async fn GetAllCircuitBreakerStatistics(
		&self,
	) -> Vec<CircuitStatistics> {
		let Breakers: Vec<Arc<CircuitBreaker>> = self
			.circuit_breakers
			.range_cloned::<String, _>(..)
			.map(|(_, Breaker)| Breaker)
			.collect();

		let mut stats = Vec::new();

		for breaker in Breakers {
			stats.push(breaker.GetStatistics().await);
		}

		stats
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

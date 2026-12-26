impl Struct {

	/// Return statistics for every registered circuit breaker.
	pub async fn GetAllCircuitBreakerStatistics(
		&self,
	) -> Vec<CircuitStatistics> {
		let Breakers:Vec<Arc<CircuitBreaker>> = self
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

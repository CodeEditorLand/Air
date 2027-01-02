//! # LibraryAir::Resilience::ResilienceOrchestrator::Get::GetAllBulkheadStatistics: return statistics for every registered bulkhead

impl ResilienceResilienceOrchestrator {
	/// Return statistics for every registered bulkhead.
	pub async fn GetAllBulkheadStatistics(&self) -> Vec<BulkheadStatistics> {
		let Bulkheads: Vec<Arc<BulkheadExecutor>> = self
			.bulkheads
			.range_cloned::<String, _>(..)
			.map(|(_, Bulkhead)| Bulkhead)
			.collect();

		let mut stats = Vec::new();

		for bulkhead in Bulkheads {
			stats.push(bulkhead.GetStatistics().await);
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

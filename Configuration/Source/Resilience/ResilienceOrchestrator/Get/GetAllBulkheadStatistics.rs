impl Struct {

	/// Return statistics for every registered bulkhead.
	pub async fn GetAllBulkheadStatistics(&self) -> Vec<BulkheadStatistics> {
		let Bulkheads:Vec<Arc<BulkheadExecutor>> = self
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

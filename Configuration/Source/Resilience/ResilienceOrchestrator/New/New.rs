//! # LibraryAir::Resilience::ResilienceOrchestrator::New::New: create an orchestrator with empty maps and a `RetryManager` for `retry_policy`

impl ResilienceResilienceOrchestrator {
	/// Create an orchestrator with empty maps and a `RetryManager` for
	/// `retry_policy`.
	pub fn new(retry_policy: RetryPolicy) -> Self {
		Self {
			bulkheads: Arc::new(BBTreeMap::new()),

			circuit_breakers: Arc::new(BBTreeMap::new()),

			retry_manager: Arc::new(RetryManager::new(retry_policy)),
		}
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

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

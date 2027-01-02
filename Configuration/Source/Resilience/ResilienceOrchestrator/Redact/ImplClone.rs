//! # LibraryAir::Resilience::ResilienceOrchestrator::Redact::ImplClone: clone shares the breaker and bulkhead maps and the retry manager

impl Clone for ResilienceResilienceOrchestrator {
	/// Clone shares the breaker and bulkhead maps and the retry manager.
	fn clone(&self) -> Self {
		Self {
			bulkheads: self.bulkheads.clone(),

			circuit_breakers: self.circuit_breakers.clone(),

			retry_manager: self.retry_manager.clone(),
		}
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

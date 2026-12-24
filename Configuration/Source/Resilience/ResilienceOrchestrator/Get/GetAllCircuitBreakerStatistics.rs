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
use crate::dev_log;
use crate::Resilience::BulkheadConfig::Struct as BulkheadConfig;
use crate::Resilience::BulkheadExecutor::Struct as BulkheadExecutor;
use crate::Resilience::BulkheadStatistics::Struct as BulkheadStatistics;
use crate::Resilience::CircuitBreaker::Struct as CircuitBreaker;
use crate::Resilience::CircuitBreakerConfig::Struct as CircuitBreakerConfig;
use crate::Resilience::CircuitState::Enum as CircuitState;
use crate::Resilience::CircuitStatistics::Struct as CircuitStatistics;
use crate::Resilience::Retry::ErrorClass::Enum as ErrorClass;
use crate::Resilience::Retry::RetryEvent::Struct as RetryEvent;
use crate::Resilience::Retry::RetryManager::Struct as RetryManager;
use crate::Resilience::Retry::RetryPolicy::Struct as RetryPolicy;
use crate::Resilience::Timeout::Struct as TimeoutManager;
use crate::Resilience::ResilienceOrchestrator::Struct;

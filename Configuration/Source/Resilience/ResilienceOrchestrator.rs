//! # LibraryAir::Resilience::ResilienceOrchestrator: combined resilience
//!
//! ## Contract
//!
//! - `new(<RetryPolicy>) -> Self`: creates an orchestrator with empty breaker
//!   and bulkhead maps and a `RetryManager` for the policy.
//! - `GetCircuitBreaker(<Service>, <Config>) -> Arc<CircuitBreaker>`: returns
//!   the existing breaker for the service or inserts a new one; no config
//!   validation.
//! - `GetBulkhead(<Service>, <Config>) -> Arc<BulkheadExecutor>`: returns the
//!   existing bulkhead for the service or inserts a new one; no config
//!   validation.
//! - `GetAllCircuitBreakerStatistics() -> Vec<CircuitStatistics>` and
//!   `GetAllBulkheadStatistics() -> Vec<BulkheadStatistics>`: snapshots for all
//!   registered services.
//! - `ExecuteResilient(<Service>, <RetryPolicy>, <CircuitConfig>,
//!   <BulkheadConfig>, <Future>) -> Result<R, String>`: validates both configs,
//!   refuses an open circuit unless `AttemptRecovery` succeeds, runs the future
//!   through the bulkhead, records breaker outcomes, publishes `RetryEvent`s
//!   and retries while attempts remain, the error is retryable and the budget
//!   allows.
//! - `ValidateConfigurations(<RetryPolicy>, <CircuitConfig>, <BulkheadConfig>)
//!   -> Result<(), String>`: validates the supplied retry policy, the
//!   orchestrator's own retry policy, the circuit config, the bulkhead config
//!   and the bulkhead timeout (mechanism: `Result`).
//! - Redacts password/token/API-key/secret/Authorization/credit-card/SSN
//!   patterns in error text before it enters a `RetryEvent` or retry log.
//!
//! ## Limits
//!
//! - `GetCircuitBreaker` and `GetBulkhead` do not validate the config they are
//!   given; validation happens only in `ExecuteResilient` and
//!   `ValidateConfigurations`.
//! - `ExecuteResilient` checks the circuit state once before the retry loop,
//!   not before each retry.
//! - `ValidateConfigurations` validates both the supplied policy and the
//!   orchestrator's own policy; a failure in either is returned.
//! - `RedactSensitiveData` is best-effort regex substitution over
//!   `password`/`passwd`/`pwd`, `token`, `api_key`/`private_key`, `secret`,
//!   `Authorization: Bearer`, bare `Bearer` tokens, `credit_card`, `ssn` and
//!   URL userinfo credentials; it does not redact arbitrary unlabelled secrets,
//!   and the compiled patterns are static so none is skipped.
//! - Retry budgets: the first `CanRetry` for a service inserts a budget and
//!   returns `false` without consuming an attempt.

#[path = "ResilienceOrchestrator/New.rs"]
pub mod New;

#[path = "ResilienceOrchestrator/Get.rs"]
pub mod Get;

#[path = "ResilienceOrchestrator/Redact.rs"]
pub mod Redact;

/// Orchestrator combining retry, circuit breaking and bulkhead limits.
pub struct ResilienceResilienceOrchestrator {
	/// Retry policy and per-service budgets.
	retry_manager: Arc<RetryManager>,

	/// Breakers keyed by service name.
	circuit_breakers: Arc<BBTreeMap<String, Arc<CircuitBreaker>>>,

	/// Bulkheads keyed by service name.
	bulkheads: Arc<BBTreeMap<String, Arc<BulkheadExecutor>>>,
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

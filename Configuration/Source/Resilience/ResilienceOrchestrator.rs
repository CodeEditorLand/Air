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
//!   -> Result<(), String>`: validates the orchestrator's retry policy, the
//!   circuit config, the bulkhead config and the bulkhead timeout (mechanism:
//!   `Result`).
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
//! - `ValidateConfigurations` ignores its `_RetryPolicy` argument and validates
//!   the orchestrator's own policy.
//! - `RedactSensitiveData` is best-effort regex substitution; it does not
//!   redact arbitrary secrets and skips a pattern that fails to compile.
//! - Retry budgets: the first `CanRetry` for a service inserts a budget and
//!   returns `false` without consuming an attempt.

#[path = "ResilienceOrchestrator/New.rs"]
pub mod New;

#[path = "ResilienceOrchestrator/Get.rs"]
pub mod Get;

#[path = "ResilienceOrchestrator/Redact.rs"]
pub mod Redact;

/// Orchestrator combining retry, circuit breaking and bulkhead limits.
pub struct Struct {
	/// Retry policy and per-service budgets.
	retry_manager:Arc<RetryManager>,

	/// Breakers keyed by service name.
	circuit_breakers:Arc<BBTreeMap<String, Arc<CircuitBreaker>>>,

	/// Bulkheads keyed by service name.
	bulkheads:Arc<BBTreeMap<String, Arc<BulkheadExecutor>>>,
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

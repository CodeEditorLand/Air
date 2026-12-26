//! # LibraryAir::Resilience::Retry: backoff retry with jitter and budgets
//!
//! ## Contract
//!
//! - `ErrorClass { Transient, NonRetryable, RateLimited, ServerError, Unknown
//!   }`: error classification.
//! - `RetryPolicy { MaxRetries, InitialIntervalMs, MaxIntervalMs,
//!   BackoffMultiplier, JitterFactor, BudgetPerMinute, ErrorClassification }`:
//!   serializable retry settings; `Default` uses 3 retries, 1000 ms initial,
//!   32000 ms max, 2.0 multiplier, 0.1 jitter, 100 calls/min and eleven
//!   message-pattern entries.
//! - `RetryEvent { Service, Attempt, ErrorClass, DelayMs, Success, ErrorMessage
//!   }`: serializable telemetry event.
//! - `RetryManager::new(<Policy>) -> Self`: creates a manager with an empty
//!   budget map and a broadcast channel (capacity 1000) for `RetryEvent`.
//! - `CalculateRetryDelay(<Attempt>) -> Duration`: exponential backoff with
//!   jitter, capped at `MaxIntervalMs`; attempt 0 returns zero.
//! - `CalculateAdaptiveRetryDelay(<ErrorType>, <Attempt>) -> Duration`: looks
//!   up `ErrorType` in `ErrorClassification` and chooses 5 s per attempt for
//!   rate limits, `InitialIntervalMs * 2^attempt` for server errors, backoff
//!   for transient errors and 100 ms otherwise.
//! - `ClassifyError(<Message>) -> ErrorClass`: case-insensitive substring match
//!   over `ErrorClassification` keys with `_` treated as a space; `Unknown`
//!   when none matches.
//! - `CanRetry(<Service>) -> bool`: returns whether the per-service budget
//!   allows another attempt; a newly inserted service budget returns `false`
//!   without recording an attempt.
//! - `PublishRetryEvent(<RetryEvent>)`: sends the event on the broadcast
//!   channel, ignoring the absence of subscribers.
//! - `ValidatePolicy() -> Result<(), String>`: refuses zero retries, zero or
//!   inverted intervals, a multiplier at or below 1.0, a jitter outside 0..=1
//!   and a zero budget (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `ClassifyError` iterates a `HashMap`, so overlapping patterns (for example
//!   `timeout` and `gateway_timeout`) resolve in unspecified order.
//! - `CalculateAdaptiveRetryDelay` looks up the exact message key, not the
//!   classified error, and can overflow `u32`/`u64` for large attempts.
//! - `CanRetry` records an attempt only when the service budget already exists.
//! - `ValidatePolicy` accepts a NaN `JitterFactor` because both comparisons
//!   return `false`.
//! - No retry loop here; `ResilienceOrchestrator::ExecuteResilient` owns it.
//!
//! Cohesive mechanism: `RetryPolicy`, `RetryManager`, `RetryEvent` and
//! `ErrorClass` share the budget map and event channel.
//! Implementation detail: `RetryBudget` is used only by
//! `RetryManager::CanRetry`.

#[path = "Retry/ErrorClass.rs"]
pub mod ErrorClass;

#[path = "Retry/RetryPolicy.rs"]
pub mod RetryPolicy;

#[path = "Retry/RetryBudget.rs"]
pub mod RetryBudget;

#[path = "Retry/RetryEvent.rs"]
pub mod RetryEvent;

#[path = "Retry/RetryManager.rs"]
pub mod RetryManager;

use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::broadcast;

use crate::dev_log;

//! # Air::Resilience: resilience patterns for service calls
//!
//! ## What this is
//!
//! Retry (exponential backoff with jitter), circuit breaker (fault isolation,
//! transitions, telemetry events), bulkhead (concurrency and queue limits)
//! and timeout management (cascading deadlines); it declares `Retry`,
//! `Timeout`, `CircuitState`, `CircuitBreakerConfig`, `CircuitEvent`,
//! `CircuitBreaker`, `CircuitStatistics`, `BulkheadConfig`,
//! `BulkheadStatistics`, `BulkheadExecutor` and `ResilienceOrchestrator`.
//!
//! ## What it refuses
//!
//! - Sensitive data in events: error messages are redacted and no request
//!   payloads or service names are published un-sanitized.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Retry;

pub mod Timeout;

pub mod CircuitState;

pub mod CircuitBreakerConfig;

pub mod CircuitEvent;

pub mod CircuitBreaker;

pub mod CircuitStatistics;

pub mod BulkheadConfig;

pub mod BulkheadStatistics;

pub mod BulkheadExecutor;

pub mod ResilienceOrchestrator;

#[cfg(test)]
mod Test;

//! # LibraryAir::Resilience: resilience patterns for service calls
//!
//! ## Contract
//!
//! - `Retry`, `Timeout`, `CircuitState`, `CircuitBreakerConfig`,
//!   `CircuitEvent`, `CircuitBreaker`, `CircuitStatistics`, `BulkheadConfig`,
//!   `BulkheadStatistics`, `BulkheadExecutor` and `ResilienceOrchestrator`:
//!   child modules of the resilience surface.
//! - `Test`: unit test module, compiled only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   behaviour and guarantees.
//!
//! ## Categories
//!
//! - `Circuit` groups `CircuitState`, `CircuitBreakerConfig`, `CircuitEvent`,
//!   `CircuitBreaker` and `CircuitStatistics`.
//! - `Bulkhead` groups `BulkheadConfig`, `BulkheadStatistics`,
//!   `BulkheadExecutor` and `ResilienceOrchestrator`.
//! - `Retries` groups `Retry` and `Timeout`.
//! - `Tests` is the private `#[cfg(test)]` test module.
//!
//! The public categories are re-exported at this root, so every original public
//! path (`Resilience::<Child>`) remains valid.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Circuit;

pub mod Bulkhead;

pub mod Retries;

#[cfg(test)]
mod Tests;

pub use Circuit::*;

pub use Bulkhead::*;

pub use Retries::*;

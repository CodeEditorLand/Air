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

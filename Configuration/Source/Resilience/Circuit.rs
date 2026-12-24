//! # LibraryAir::Resilience::Circuit: circuit breaker state and configuration
//!
//! Router for the circuit children; each child owns its contract.

#[path = "CircuitState.rs"]
pub mod CircuitState;

#[path = "CircuitBreakerConfig.rs"]
pub mod CircuitBreakerConfig;

#[path = "CircuitEvent.rs"]
pub mod CircuitEvent;

#[path = "CircuitBreaker.rs"]
pub mod CircuitBreaker;

#[path = "CircuitStatistics.rs"]
pub mod CircuitStatistics;

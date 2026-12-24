//! # LibraryAir::Resilience::Retries: retry backoff and timeout deadlines
//!
//! Router for the retry and timeout children; each child owns its contract.

#[path = "Retry.rs"]
pub mod Retry;

#[path = "Timeout.rs"]
pub mod Timeout;

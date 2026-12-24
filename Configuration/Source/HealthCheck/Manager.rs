//! # LibraryAir::HealthCheck::Manager: the health registry
//!
//! ## Contract
//!
//! - `HealthCheckManager`: the health registry that runs probes, records
//!   history and dispatches recovery.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `HealthCheckManager` owns the
//!   checks, history and recovery.

pub mod HealthCheckManager;

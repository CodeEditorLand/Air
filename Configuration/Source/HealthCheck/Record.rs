//! # LibraryAir::HealthCheck::Record: health check records
//!
//! ## Contract
//!
//! - `HealthCheckConfig`, `HealthCheckRecord`, `HealthCheckResponse`,
//!   `HealthStatistics`, `PerformanceIndicators`, `RecoveryAction`,
//!   `ResourceWarning` and `ServiceHealth`: the configuration, history and
//!   report records.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its record.

pub mod HealthCheckConfig;

pub mod HealthCheckRecord;

pub mod HealthCheckResponse;

pub mod HealthStatistics;

pub mod PerformanceIndicators;

pub mod RecoveryAction;

pub mod ResourceWarning;

pub mod ServiceHealth;

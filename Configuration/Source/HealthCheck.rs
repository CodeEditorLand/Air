//! # LibraryAir::HealthCheck: health monitoring and recovery
//!
//! ## Contract
//!
//! - `DegradationLevel`, `HealthCheckConfig`, `HealthCheckLevel`,
//!   `HealthCheckManager`, `HealthCheckRecord`, `HealthCheckResponse`,
//!   `HealthStatistics`, `HealthStatus`, `PerformanceIndicators`,
//!   `RecoveryAction`, `RecoveryActionType`, `RecoveryTrigger`,
//!   `ResourceWarning`, `ResourceWarningType`, `ServiceHealth`,
//!   `WarningSeverity`: the sixteen children this module declares.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `HealthCheckManager` owns the
//!   checks, history and recovery, and the remaining children own their value
//!   types.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DegradationLevel;

pub mod HealthCheckConfig;

pub mod HealthCheckLevel;

pub mod HealthCheckManager;

pub mod HealthCheckRecord;

pub mod HealthCheckResponse;

pub mod HealthStatistics;

pub mod HealthStatus;

pub mod PerformanceIndicators;

pub mod RecoveryAction;

pub mod RecoveryActionType;

pub mod RecoveryTrigger;

pub mod ResourceWarning;

pub mod ResourceWarningType;

pub mod ServiceHealth;

pub mod WarningSeverity;

#[cfg(test)]
mod Test;

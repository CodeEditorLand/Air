//! # LibraryAir::HealthCheck: health monitoring and recovery
//!
//! ## Contract
//!
//! - `Contract`, `Record`, `Manager` and `Test`: the category routers for the
//!   sixteen health children.
//!   - `Contract`: `DegradationLevel`, `HealthCheckLevel`, `HealthStatus`,
//!     `RecoveryActionType`, `RecoveryTrigger`, `ResourceWarningType`,
//!     `WarningSeverity`.
//!   - `Record`: `HealthCheckConfig`, `HealthCheckRecord`,
//!     `HealthCheckResponse`, `HealthStatistics`, `PerformanceIndicators`,
//!     `RecoveryAction`, `ResourceWarning`, `ServiceHealth`; the five
//!     measurement rows are canonical `Common::Notice` Container rows (`*Kind`
//!     + `*Row` + `ContainerMeasure`), while
//!     `HealthCheckResponse`/`ResourceWarning` stay boundary serde payloads.
//!   - `Manager`: `HealthCheckManager`.
//!   - `Test`: health check manager unit tests.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Manager::HealthCheckManager`
//!   owns the checks, history and recovery, and the remaining children own
//!   their value types.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Record;

pub mod Manager;

#[cfg(test)]
mod Test;

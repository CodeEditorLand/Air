//! # LibraryAir::HealthCheck::Record: health check records
//!
//! ## Contract
//!
//! - `HealthCheckConfig`, `HealthCheckRecord`, `HealthCheckResponse`,
//!   `HealthStatistics`, `PerformanceIndicators`, `RecoveryAction`,
//!   `ResourceWarning` and `ServiceHealth`: the configuration, history and
//!   report records. `HealthCheckRecord`, `HealthStatistics`,
//!   `PerformanceIndicators`, `RecoveryAction` and `ServiceHealth` are
//!   canonical `Common::Notice` Container measurement rows (`<Name>Kind` +
//!   `<Name>Row` + populated `ContainerMeasure`, `NoticeID` and `Validate`);
//!   `HealthCheckResponse`, `HealthCheckConfig` and `ResourceWarning` stay
//!   boundary serde payloads.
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

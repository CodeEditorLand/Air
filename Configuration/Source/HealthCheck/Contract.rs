//! # LibraryAir::HealthCheck::Contract: health vocabulary
//!
//! ## Contract
//!
//! - `DegradationLevel`, `HealthCheckLevel`, `HealthStatus`,
//!   `RecoveryActionType`, `RecoveryTrigger`, `ResourceWarningType` and
//!   `WarningSeverity`: the enums the health records and manager share.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its enum.

pub mod DegradationLevel;

pub mod HealthCheckLevel;

pub mod HealthStatus;

pub mod RecoveryActionType;

pub mod RecoveryTrigger;

pub mod ResourceWarningType;

pub mod WarningSeverity;

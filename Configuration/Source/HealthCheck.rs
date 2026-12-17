//! # Air::HealthCheck: health monitoring and recovery
//!
//! ## What this is
//!
//! Air's health system: multi-level checks (alive/responsive/functional) over
//! authentication, updates, downloader, indexing, gRPC and connections, with
//! history, circuit breaking, timeouts and recovery actions (restart,
//! connection reset, cache clear, config reload, escalation); it declares
//! `DegradationLevel`, `HealthCheckConfig`, `HealthCheckLevel`,
//! `HealthCheckManager`, `HealthCheckRecord`, `HealthCheckResponse`,
//! `HealthStatistics`, `HealthStatus`, `PerformanceIndicators`,
//! `RecoveryAction` and `RecoveryActionType`.
//!
//! ## What it refuses
//!
//! - Unresponsive or failing services: marked unhealthy after consecutive
//!   failures, then recovered or escalated per `HealthCheckConfig`.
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

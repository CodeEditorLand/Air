//! # HealthCheck::Manager::HealthCheckManager: the health registry
//!
//! ## Contract
//!
//! - `HealthCheckManager::new(<Config>) -> Self`: registry with an empty status
//!   map, history and recovery-action map, and the given or default
//!   configuration.
//! - `AttachApplicationState(&self, <State>)`: attaches the application state
//!   read by the probes; later calls are ignored.
//! - `RegisterService(&self, <Name>, <Level>) -> Result<()>`: inserts the
//!   service as `Unknown` with failure count 0.
//! - `CheckService(&self, <Name>) -> Result<HealthStatus>`: runs the named
//!   service's probe under a 10 s timeout, updates the status, appends a
//!   history record, triggers recovery when enabled and returns the status.
//! - `GetOverallHealth(&self) -> HealthStatus`: `Unhealthy` if any service is,
//!   else `Degraded` if any is, else `Healthy` if any is, else `Unknown`.
//! - `GetHealthHistory(&self, <Service>, <Limit>) -> Vec<HealthCheckRecord>`:
//!   newest-first records, optionally filtered and limited.
//! - `GetHealthStatistics(&self) -> HealthStatistics`: status counts plus the
//!   average response time and healthy-record percentage over history.
//! - `MUST` record every check that updates a service in `HealthHistory`
//!   (mechanism: `RecordHealthCheck` after `UpdateServiceHealth`).
//! - `MUST NOT` grow history past `HistoryRetention`: one oldest record is
//!   removed per append (mechanism: the trim in `RecordHealthCheck`).
//! - Refuses a check for an unregistered service: `UpdateServiceHealth` returns
//!   `Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Probes require `AttachApplicationState`; without it a check reports
//!   `Unhealthy`. The authentication, updates, downloader and indexing probes
//!   read the service's recorded `ServiceStatus`, the gRPC probe connects to
//!   the effective bind address recorded on the application state, and the
//!   connections probe reads `GetConnectionHealthReport`. The configuration's
//!   `ResponseTimeThresholdMs` is used only for recovery decisions.
//! - Recovery is dispatched by hard-coded service-name match (`authentication`,
//!   `updates`, `downloader`, `indexing`, `grpc`, `connections`); the restart
//!   functions log their actions. `RecoveryTrigger` and `RecoveryActionType`
//!   values are not consulted.
//! - `HandleCriticalAlerts` fires every registered recovery action for an
//!   `Unhealthy` service while `RetryCount < MaxRetries` (increments
//!   `RetryCount`, then runs `PerformRecoveryAction`);
//!   `HandleResponseTimeRecovery` fires actions whose `Trigger` is
//!   `ResponseTimeExceeds(limit)` with `ResponseTime > limit` the same way.
//!   `RecoveryActionType` values are not consulted.
//! - `GetHealthStatistics` divides by the history length, so records with no
//!   measured response time still count toward the average denominator.

pub mod New;

pub mod Check;

pub mod Handle;

pub mod Restartg;

/// Health check manager: status map, history, recovery rules and thresholds.
#[derive(Debug)]
pub struct Struct {
	/// Service health status
	ServiceHealth:Arc<BBTreeMap<String, ServiceHealth>>,

	/// Health check history
	HealthHistory:Arc<RwLock<Vec<HealthCheckRecord>>>,

	/// Recovery actions, keyed by action name; stored but not consulted
	RecoveryActions:Arc<BBTreeMap<String, RecoveryAction>>,

	/// Health check configuration
	config:HealthCheckConfig,

	/// Application state read by the probes; set by `AttachApplicationState`.
	State:OnceLock<Arc<ApplicationState>>,
}

use std::sync::{Arc, OnceLock};

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as ApplicationState;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::HealthCheck::Record::HealthCheckConfig::Struct as HealthCheckConfig;
use crate::HealthCheck::Contract::HealthCheckLevel::Enum as HealthCheckLevel;
use crate::HealthCheck::Record::HealthCheckRecord::Struct as HealthCheckRecord;
use crate::HealthCheck::Record::HealthStatistics::Struct as HealthStatistics;
use crate::HealthCheck::Contract::HealthStatus::Enum as HealthStatus;
use crate::HealthCheck::Record::RecoveryAction::Struct as RecoveryAction;
use crate::HealthCheck::Record::ServiceHealth::Struct as ServiceHealth;

//! # HealthCheck::Contract::RecoveryActionType: what a check may prescribe
//!
//! ## Contract
//!
//! - `Enum { RestartService, ResetConnection, ClearCache, ReloadConfiguration,
//!   Escalate }`: the closed set of remedies a failing check can name.
//! - `MUST NOT` name an action outside the set: a new remedy is a new variant
//!   (mechanism: enum type).
//!
//! ## Limits
//!
//! - Names the remedy only; `HealthCheckManager::PerformRecoveryAction` does
//!   not read this enum and dispatches by service name instead.

/// Recovery action types.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContractRecoveryActionType {

	/// Restart the service.
	RestartService,

	/// Reset connection.
	ResetConnection,

	/// Clear cache.
	ClearCache,

	/// Reload configuration.
	ReloadConfiguration,

	/// Escalate to higher level.
	Escalate,
}

use serde::{Deserialize, Serialize};

//! # HealthCheck::Record::RecoveryAction: one configured remedy
//!
//! ## Contract
//!
//! - `Struct { Name, ServiceName, Trigger, Action, MaxRetries, RetryCount }`: a
//!   named recovery rule for one service.
//!
//! ## Limits
//!
//! - `HealthCheckManager::RegisterRecoveryAction` stores rules by `Name`, but
//!   the recovery path does not consult them; it dispatches on `ServiceName`
//!   strings.
//! - `MaxRetries` and `RetryCount` are plain fields; nothing reads or updates
//!   them.

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::RecoveryActionType::Enum as RecoveryActionType;
use crate::HealthCheck::Contract::RecoveryTrigger::Enum as RecoveryTrigger;

/// Recovery action configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Action name, used as the map key.
	pub Name:String,

	/// Service the rule applies to.
	pub ServiceName:String,

	/// Condition that fires the action.
	pub Trigger:RecoveryTrigger,

	/// Action to take.
	pub Action:RecoveryActionType,

	/// Maximum retry attempts.
	pub MaxRetries:u32,

	/// Current retry count.
	pub RetryCount:u32,
}

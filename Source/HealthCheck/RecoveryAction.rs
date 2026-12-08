//! # HealthCheck::RecoveryAction: one configured remedy
//!
//! ## What this is
//!
//! A named recovery rule: which service it applies to, the trigger condition
//! that fires it, and the action to take.
//!
//! ## What it refuses
//!
//! - An unprovoked action: `Trigger` is required, so a remedy cannot be
//!   configured without the condition that justifies it.

use serde::{Deserialize, Serialize};

use super::{
	RecoveryActionType::RecoveryActionType,
	RecoveryTrigger::RecoveryTrigger,
};

/// Recovery action configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryAction {
	/// Action name
	pub Name:String,

	/// Service name
	pub ServiceName:String,

	/// Trigger condition
	pub Trigger:RecoveryTrigger,

	/// Action to take
	pub Action:RecoveryActionType,

	/// Maximum retry attempts
	pub MaxRetries:u32,

	/// Current retry count
	pub RetryCount:u32,
}

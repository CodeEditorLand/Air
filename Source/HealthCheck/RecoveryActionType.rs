//! # HealthCheck::RecoveryActionType: what a check may prescribe
//!
//! ## What this is
//!
//! The closed set of remedies - restart the service, reset the connection, clear
//! the cache, reload the configuration, escalate - that a failing check can ask
//! for.
//!
//! ## What it refuses
//!
//! - An unnamed action: the set is closed, so a recovery that does something new
//!   adds a variant rather than hiding behind a string.

use serde::{Deserialize, Serialize};

/// Recovery action types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecoveryActionType {
	/// Restart the service
	RestartService,

	/// Reset connection
	ResetConnection,

	/// Clear cache
	ClearCache,

	/// Reload configuration
	ReloadConfiguration,

	/// Escalate to higher level
	Escalate,
}

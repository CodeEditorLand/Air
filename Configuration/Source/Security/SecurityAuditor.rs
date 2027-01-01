//! # LibraryAir::Security::SecurityAuditor: the audit log
//!
//! ## Contract
//!
//! - `new(<Retention>) -> Self`: creates an empty event history with the given
//!   retention cap.
//! - `LogEvent(<Event>)`: appends the event, removes the oldest when the
//!   history exceeds `retention`, and logs the type, details and source IP via
//!   `dev_log!`.
//! - `GetEvents(<EventType>, <Limit>) -> Vec<SecurityEvent>`: returns matching
//!   events newest first, truncated to `Limit` after filtering.
//! - `GetCriticalEvents(<Limit>) -> Vec<SecurityEvent>`: returns `Critical`
//!   events from the newest `Limit` events.
//!
//! ## Limits
//!
//! - The history is bounded to `retention`; `LogEvent` drops one oldest event
//!   per call over the cap, so the length never exceeds it.
//! - `GetCriticalEvents` applies `Limit` before filtering by severity, so it
//!   can return fewer than `Limit` critical events even when older ones exist.
//! - Events are kept in memory only; `dev_log!` is the only external output.

#[path = "SecurityAuditor/Events.rs"]
pub mod Events;

#[path = "SecurityAuditor/ImplClone.rs"]
pub mod ImplClone;

/// Security auditor for logging security events.
pub struct SecuritySecurityAuditor {
	/// Event history.
	Events: Arc<RwLock<Vec<SecurityEvent>>>,

	/// Event retention count.
	retention: usize,
}

use std::sync::Arc;

use tokio::sync::RwLock;

use crate::{
	Security::{
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	},
	dev_log,
};

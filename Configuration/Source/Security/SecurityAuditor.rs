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

use std::sync::Arc;

use tokio::sync::RwLock;

use crate::dev_log;

use super::{
	SecurityEvent::Struct as SecurityEvent,
	SecurityEventType::Enum as SecurityEventType,
	SecuritySeverity::Enum as SecuritySeverity,
};

/// Security auditor for logging security events.
pub struct Struct {

	/// Event history.
	Events:Arc<RwLock<Vec<SecurityEvent>>>,

	/// Event retention count.
	retention:usize,
}

impl Struct {

	/// Create an empty auditor retaining at most `retention` events.
	pub fn new(retention:usize) -> Self {
		Self { Events:Arc::new(RwLock::new(Vec::new())), retention }
	}

	/// Append `event`, drop the oldest when over `retention`, and log it via
	/// `dev_log!`.
	pub async fn LogEvent(&self, event:SecurityEvent) {
		let mut Events = self.Events.write().await;

		Events.push(event.clone());

		// Trim to retention limit
		if Events.len() > self.retention {
			Events.remove(0);
		}

		// Log to system logger
		dev_log!(
			"security",

			"{:?}: {} - {}",

			event.EventType,

			event.Details,

			event.SourceIp.as_deref().unwrap_or("N/A")
		);
	}

	/// Return events newest first, optionally filtered by `event_type` and
	/// truncated to `limit`.
	pub async fn GetEvents(
		&self,

		event_type:Option<SecurityEventType>,

		limit:Option<usize>,
	) -> Vec<SecurityEvent> {
		let Events = self.Events.read().await;

		let mut filtered:Vec<SecurityEvent> = match event_type {
			Some(evt_type) => {
				Events
					.iter()
					.filter(|e| e.EventType == evt_type)
					.cloned()
					.collect()
			},

			None => Events.clone(),
		};

		// Reverse to get most recent first
		filtered.reverse();

		// Apply limit
		match limit {
			Some(limit) => {
				filtered.truncate(limit);
			},

			None => {},
		}

		filtered
	}

	/// Return `Critical` events from the newest `limit` events.
	pub async fn GetCriticalEvents(&self, limit:usize) -> Vec<SecurityEvent> {
		self.GetEvents(None, Some(limit))
			.await
			.into_iter()
			.filter(|e| e.Severity == SecuritySeverity::Critical)
			.collect()
	}
}

impl Clone for Struct {

	/// Clone shares the event history and retention with the original.
	fn clone(&self) -> Self {
		Self { Events:self.Events.clone(), retention:self.retention }
	}
}

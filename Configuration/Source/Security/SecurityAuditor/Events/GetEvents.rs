//! # Security::SecurityAuditor::Events::GetEvents: return events newest first, optionally filtered by `event_type` and truncated to `limit`

impl SecuritySecurityAuditor {
	/// Return events newest first, optionally filtered by `event_type` and
	/// truncated to `limit`.
	pub async fn GetEvents(
		&self,

		event_type: Option<SecurityEventType>,

		limit: Option<usize>,
	) -> Vec<SecurityEvent> {
		let Events = self.Events.read().await;

		let mut filtered: Vec<SecurityEvent> = match event_type {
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
}

use std::sync::Arc;

use tokio::sync::RwLock;

use crate::{
	Security::{
		SecurityAuditor::SecuritySecurityAuditor,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	},
	dev_log,
};

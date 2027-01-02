//! # Security::SecurityAuditor::Events::LogEvent: append `event`, drop the oldest when over `retention`, and log it via `dev_log!`

impl SecuritySecurityAuditor {
	/// Append `event`, drop the oldest when over `retention`, and log it via
	/// `dev_log!`.
	pub async fn LogEvent(&self, event: SecurityEvent) {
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
			event.SourceIP.as_deref().unwrap_or("N/A")
		);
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

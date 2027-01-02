//! # Security::SecurityAuditor::Events::GetCriticalEvents: return `Critical` events from the newest `limit` events

impl SecuritySecurityAuditor {
	/// Return `Critical` events from the newest `limit` events.
	pub async fn GetCriticalEvents(&self, limit: usize) -> Vec<SecurityEvent> {
		self.GetEvents(None, Some(limit))
			.await
			.into_iter()
			.filter(|e| e.Severity == SecuritySeverity::Critical)
			.collect()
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

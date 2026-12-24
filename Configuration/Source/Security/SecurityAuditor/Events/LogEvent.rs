use std::sync::Arc;
use tokio::sync::RwLock;
use crate::dev_log;
use crate::Security::SecurityEvent::Struct as SecurityEvent;
use crate::Security::SecurityEventType::Enum as SecurityEventType;
use crate::Security::SecuritySeverity::Enum as SecuritySeverity;
use crate::Security::SecurityAuditor::Struct;

impl Struct {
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
}

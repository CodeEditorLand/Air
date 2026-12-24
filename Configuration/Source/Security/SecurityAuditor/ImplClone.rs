use std::sync::Arc;
use tokio::sync::RwLock;
use crate::dev_log;
use crate::Security::SecurityEvent::Struct as SecurityEvent;
use crate::Security::SecurityEventType::Enum as SecurityEventType;
use crate::Security::SecuritySeverity::Enum as SecuritySeverity;
use crate::Security::SecurityAuditor::Struct;

impl Clone for Struct {
	/// Clone shares the event history and retention with the original.
	fn clone(&self) -> Self {
		Self { Events:self.Events.clone(), retention:self.retention }
	}
}

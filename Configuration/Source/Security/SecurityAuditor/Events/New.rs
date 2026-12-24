use std::sync::Arc;
use tokio::sync::RwLock;
use crate::dev_log;
use crate::Security::SecurityEvent::Struct as SecurityEvent;
use crate::Security::SecurityEventType::Enum as SecurityEventType;
use crate::Security::SecuritySeverity::Enum as SecuritySeverity;
use crate::Security::SecurityAuditor::Struct;

impl Struct {
	/// Create an empty auditor retaining at most `retention` events.
	pub fn new(retention:usize) -> Self {
		Self { Events:Arc::new(RwLock::new(Vec::new())), retention }
	}
}

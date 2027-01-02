//! # Security::SecurityAuditor::Events::New: create an empty auditor retaining at most `retention` events

impl SecuritySecurityAuditor {
	/// Create an empty auditor retaining at most `retention` events.
	pub fn new(retention: usize) -> Self {
		Self { Events: Arc::new(RwLock::new(Vec::new())), retention }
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

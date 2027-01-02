//! # LibraryAir::Security::SecurityAuditor::ImplClone: clone shares the event history and retention with the original

impl Clone for SecuritySecurityAuditor {
	/// Clone shares the event history and retention with the original.
	fn clone(&self) -> Self {
		Self { Events: self.Events.clone(), retention: self.retention }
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

impl Clone for Struct {

	/// Clone shares the event history and retention with the original.
	fn clone(&self) -> Self {
		Self { Events:self.Events.clone(), retention:self.retention }
	}
}

use std::sync::Arc;

use tokio::sync::RwLock;

use crate::{
	Security::{
		SecurityAuditor::Struct,
		SecurityEvent::Struct as SecurityEvent,
		SecurityEventType::Enum as SecurityEventType,
		SecuritySeverity::Enum as SecuritySeverity,
	},
	dev_log,
};

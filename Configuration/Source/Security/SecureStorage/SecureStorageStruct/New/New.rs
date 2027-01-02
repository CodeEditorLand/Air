//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::New::New: create a store around `master_key`, set `key_version` to 1 and spawn a `KeyGenerated` audit event

impl SecureStorageSecureStorageStruct {
	/// Create a store around `master_key`, set `key_version` to 1 and spawn a
	/// `KeyGenerated` audit event.
	pub fn New(master_key: Vec<u8>, auditor: SecurityAuditorType) -> Self {
		let key = SecureBytesType::new(master_key);

		// Log key generation event
		let event = SecurityEvent {
			ClientID: None,

			Details: "Master key generated for secure storage".to_string(),

			EventType: SecurityEventType::KeyGenerated,

			Metadata: {
				let mut meta = BBTreeMap::new();

				meta.insert("key_version".to_string(), "1".to_string());

				meta
			},

			Severity: SecuritySeverity::Warning,

			SourceIP: None,

			Timestamp: crate::Utility::CurrentTimestamp(),
		};

		let auditor_clone = auditor.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				auditor_clone.LogEvent(event).await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		Self {
			auditor,

			credentials: Arc::new(bbtree::BBTreeMap::new()),

			key_version: Arc::new(AtomicU32::new(1)),

			master_key: Arc::new(RwLock::new(key)),
		}
	}
}

use std::sync::{
	Arc,
	RwLock,
	atomic::{AtomicU32, Ordering},
};

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use ring::pbkdf2;
use rand::{Rng, rng};
use base64::{Engine, engine::general_purpose::STANDARD};

use crate::{
	AirError,
	Result,
	Security::{
		SecureBytes::SecuritySecureBytes as SecureBytesType,
		SecureStorage::SecureStorageStruct::SecureStorageSecureStorageStruct,
		SecurityAuditor::SecuritySecurityAuditor as SecurityAuditorType,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	},
	dev_log,
};

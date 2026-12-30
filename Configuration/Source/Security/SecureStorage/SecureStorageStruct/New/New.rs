impl Struct {

	/// Create a store around `master_key`, set `key_version` to 1 and spawn a
	/// `KeyGenerated` audit event.
	pub fn New(master_key:Vec<u8>, auditor:SecurityAuditorType) -> Self {
		let key = SecureBytesType::new(master_key);

		// Log key generation event
		let event = SecurityEvent {
			ClientID:None,

			Details:"Master key generated for secure storage".to_string(),

			EventType:SecurityEventType::KeyGenerated,

			Metadata:{
				let mut meta = HashMap::new();

				meta.insert("key_version".to_string(), "1".to_string());

				meta
			},

			Severity:SecuritySeverity::Warning,

			SourceIP:None,

			Timestamp:crate::Utility::CurrentTimestamp(),
		};

		let auditor_clone = auditor.clone();

		tokio::spawn(async move {
			auditor_clone.LogEvent(event).await;
		});

		Self {
			auditor,

			credentials:Arc::new(BBTreeMap::new()),

			key_version:Arc::new(AtomicU32::new(1)),

			master_key:Arc::new(RwLock::new(key)),
		}
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		RwLock,
		atomic::{AtomicU32, Ordering},
	},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use ring::pbkdf2;

use rand::{Rng, rng};

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::{
	AirError,
	Result,
	Security::{
		SecureBytes::Struct as SecureBytesType,
		SecureStorage::SecureStorageStruct::Struct,
		SecurityAuditor::Struct as SecurityAuditorType,
		SecurityEvent::Struct as SecurityEvent,
		SecurityEventType::Enum as SecurityEventType,
		SecuritySeverity::Enum as SecuritySeverity,
	},
	dev_log,
};

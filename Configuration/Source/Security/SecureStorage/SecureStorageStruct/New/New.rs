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

			SourceIp:None,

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
use crate::AirError;
use crate::Result;
use crate::dev_log;
use crate::Security::SecureBytes::Struct as SecureBytesType;
use crate::Security::SecurityAuditor::Struct as SecurityAuditorType;
use crate::Security::SecurityEvent::Struct as SecurityEvent;
use crate::Security::SecurityEventType::Enum as SecurityEventType;
use crate::Security::SecuritySeverity::Enum as SecuritySeverity;
use crate::Security::SecureStorage::SecureStorageStruct::Struct;

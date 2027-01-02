//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::Derive::ClearAll: remove every credential and log a `ConfigChange` event with the count

impl SecureStorageSecureStorageStruct {
	/// Remove every credential and log a `ConfigChange` event with the count.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	pub async fn ClearAll(&self) -> Result<()> {
		let mut count = 0usize;

		let mut Keys: Vec<String> = Vec::new();

		let _ = self.credentials.scan::<String, ()>(.., |Key, _| {
			count += 1;

			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			self.credentials.remove(&Key);
		}

		// Log clear event
		let event = SecurityEvent {
			ClientID: None,

			Details: format!("All credentials cleared ({} credentials)", count),

			EventType: SecurityEventType::ConfigChange,

			Metadata: {
				let mut meta = BBTreeMap::new();

				meta.insert("credential_count".to_string(), count.to_string());

				meta
			},

			Severity: SecuritySeverity::Warning,

			SourceIP: None,

			Timestamp: crate::Utility::CurrentTimestamp(),
		};

		self.auditor.LogEvent(event).await;

		Ok(())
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

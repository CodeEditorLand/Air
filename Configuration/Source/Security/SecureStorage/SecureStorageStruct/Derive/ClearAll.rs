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

impl Struct {
	/// Remove every credential and log a `ConfigChange` event with the count.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	pub async fn ClearAll(&self) -> Result<()> {
		let mut count = 0usize;

		let mut Keys:Vec<String> = Vec::new();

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
			ClientID:None,

			Details:format!("All credentials cleared ({} credentials)", count),

			EventType:SecurityEventType::ConfigChange,

			Metadata:{
				let mut meta = HashMap::new();

				meta.insert("credential_count".to_string(), count.to_string());

				meta
			},

			Severity:SecuritySeverity::Warning,

			SourceIp:None,

			Timestamp:crate::Utility::CurrentTimestamp(),
		};

		self.auditor.LogEvent(event).await;

		Ok(())
	}
}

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

			SourceIP:None,

			Timestamp:crate::Utility::CurrentTimestamp(),
		};

		self.auditor.LogEvent(event).await;

		Ok(())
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

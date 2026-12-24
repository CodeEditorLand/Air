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
use crate::Security::SecureStorage::EncryptedCredential::Struct as EncryptedCredential;
use crate::Security::SecureStorage::SecureStorageStruct::Struct;

impl Struct {
	/// Encrypt `credential` under `key`, replacing any existing entry, and log
	/// a `ConfigChange` event.
	///
	/// # Errors
	///
	/// Propagates encryption errors; the current implementation does not fail.
	pub async fn Store(&self, key:&str, credential:&str) -> Result<()> {
		let mut rng = rng();

		let mut nonce = [0u8; 12];

		rng.fill_bytes(&mut nonce);

		// Generate a random salt for this credential
		let mut salt = [0u8; 16];

		rng.fill_bytes(&mut salt);

		// Encrypt with the derived subkey
		let cipher_text = self.EncryptCredential(credential, &nonce, &salt)?;

		let salt_b64 = STANDARD.encode(&salt);

		let nonce_b64 = STANDARD.encode(&nonce);

		let encrypted = EncryptedCredential {
			cipher_text,

			created_at:crate::Utility::CurrentTimestamp(),

			key_version:self.key_version.load(Ordering::Acquire),

			nonce:nonce_b64,

			salt:salt_b64,
		};

		if self
			.credentials
			.insert(key.to_string(), encrypted)
			.is_ok_and(|Previous| Previous.is_some())
		{
			dev_log!(
				"lifecycle",
				"warn: [SecureStorage] Credential '{}' replaced",
				key
			);
		}

		// Log credential storage event
		let event = SecurityEvent {
			ClientID:None,

			Details:format!("Credential stored for key: {}", key),

			EventType:SecurityEventType::ConfigChange,

			Metadata:HashMap::new(),

			Severity:SecuritySeverity::Informational,

			SourceIp:None,

			Timestamp:crate::Utility::CurrentTimestamp(),
		};

		self.auditor.LogEvent(event).await;

		Ok(())
	}
}

impl Struct {
	/// Decrypt the credential stored under `key` and log an `AuthSuccess` event
	/// when present; returns `Ok(None)` when absent.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the stored nonce or salt is not valid
	/// base64 or the decrypted bytes are not UTF-8.
	pub async fn Retrieve(&self, key:&str) -> Result<Option<String>> {
		match self.credentials.read(key, |_, Encrypted| Encrypted.clone()) {
			Some(encrypted) => {
				let nonce = STANDARD.decode(&encrypted.nonce).map_err(|e| {
					AirError::Internal(format!("Failed to decode nonce: {}", e))
				})?;

				let salt = STANDARD.decode(&encrypted.salt).map_err(|e| {
					AirError::Internal(format!("Failed to decode salt: {}", e))
				})?;

				let credential = self.DecryptCredential(
					&encrypted.cipher_text,
					&nonce,
					&salt,
				)?;

				// Log credential retrieval event (without exposing the
				// credential)
				let event = SecurityEvent {
					ClientID:None,

					Details:format!("Credential retrieved for key: {}", key),

					EventType:SecurityEventType::AuthSuccess,

					Metadata:HashMap::new(),

					Severity:SecuritySeverity::Informational,

					SourceIp:None,

					Timestamp:crate::Utility::CurrentTimestamp(),
				};

				self.auditor.LogEvent(event).await;

				Ok(Some(credential))
			},

			None => Ok(None),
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

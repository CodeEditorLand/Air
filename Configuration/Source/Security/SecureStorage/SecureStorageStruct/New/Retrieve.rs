//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::New::Retrieve: decrypt the credential stored under `key` and log an `AuthSuccess` event when present; returns `Ok(None)` when absent

impl SecureStorageSecureStorageStruct {
	/// Decrypt the credential stored under `key` and log an `AuthSuccess` event
	/// when present; returns `Ok(None)` when absent.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the stored nonce or salt is not valid
	/// base64 or the decrypted bytes are not UTF-8.
	pub async fn Retrieve(&self, key: &str) -> Result<Option<String>> {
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
					ClientID: None,

					Details: format!("Credential retrieved for key: {}", key),

					EventType: SecurityEventType::AuthSuccess,

					Metadata: BBTreeMap::new(),

					Severity: SecuritySeverity::Informational,

					SourceIP: None,

					Timestamp: crate::Utility::CurrentTimestamp(),
				};

				self.auditor.LogEvent(event).await;

				Ok(Some(credential))
			},

			None => Ok(None),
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

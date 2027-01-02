//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::Derive::RotateMasterKey: decrypt every stored credential, install `new_master_key`, increment `key_version` and re-encrypt each credential with a fresh salt and nonce

impl SecureStorageSecureStorageStruct {
	/// Decrypt every stored credential, install `new_master_key`, increment
	/// `key_version` and re-encrypt each credential with a fresh salt and
	/// nonce.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when a stored record cannot be decrypted,
	/// a lock is poisoned or re-encryption fails.
	pub async fn RotateMasterKey(
		&self,

		new_master_key: Vec<u8>,
	) -> Result<KeyRotationResult> {
		let old_key_version = self.key_version.load(Ordering::Acquire);

		let credentials_to_rotate: Vec<(String, EncryptedCredential)> =
			self.credentials.range_cloned::<String, _>(..).collect();

		// Decrypt under the old key before installing the replacement.
		let mut plaintexts: Vec<(String, String)> =
			Vec::with_capacity(credentials_to_rotate.len());

		for (Key, Encrypted) in &credentials_to_rotate {
			let nonce = STANDARD.decode(&Encrypted.nonce).map_err(|e| {
				AirError::Internal(format!("Failed to decode nonce: {}", e))
			})?;

			let salt = STANDARD.decode(&Encrypted.salt).map_err(|e| {
				AirError::Internal(format!("Failed to decode salt: {}", e))
			})?;

			plaintexts.push((
				Key.clone(),
				self.DecryptCredential(&Encrypted.cipher_text, &nonce, &salt)?,
			));
		}

		let new_key = SecureBytesType::new(new_master_key);

		{
			let mut Master = self.master_key.write().map_err(|_| {
				AirError::Internal("Master key lock poisoned".to_string())
			})?;

			*Master = new_key;
		}

		let new_key_version = old_key_version + 1;

		self.key_version.store(new_key_version, Ordering::Release);

		let mut rng = rng();

		let mut credentials_rotated = 0usize;

		for (Key, plaintext) in &plaintexts {
			let mut nonce = [0u8; 12];

			rng.fill_bytes(&mut nonce);

			let mut salt = [0u8; 16];

			rng.fill_bytes(&mut salt);

			let encrypted = EncryptedCredential {
				cipher_text: self
					.EncryptCredential(plaintext, &nonce, &salt)?,

				created_at: crate::Utility::CurrentTimestamp(),

				key_version: new_key_version,

				nonce: STANDARD.encode(&nonce),

				salt: STANDARD.encode(&salt),
			};

			if self.credentials.insert(Key.clone(), encrypted).is_ok() {
				credentials_rotated += 1;
			}
		}

		dev_log!(
			"security",
			"[Security] Master key rotation from version {} to {}",
			old_key_version,
			new_key_version
		);

		// Log key rotation event
		let event = SecurityEvent {
			ClientID: None,

			Details: format!(
				"Master key rotated from version {} to {}",
				old_key_version, new_key_version
			),

			EventType: SecurityEventType::KeyRotation,

			Metadata: {
				let mut meta = BBTreeMap::new();

				meta.insert(
					"old_key_version".to_string(),
					old_key_version.to_string(),
				);

				meta.insert(
					"new_key_version".to_string(),
					new_key_version.to_string(),
				);

				meta.insert(
					"credentials_rotated".to_string(),
					credentials_rotated.to_string(),
				);

				meta
			},

			Severity: SecuritySeverity::Warning,

			SourceIP: None,

			Timestamp: crate::Utility::CurrentTimestamp(),
		};

		self.auditor.LogEvent(event).await;

		Ok(KeyRotationResult {
			credentials_rotated,
			new_key_version,
			old_key_version,
			timestamp: crate::Utility::CurrentTimestamp(),
		})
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
		SecureStorage::{
			EncryptedCredential::SecureStorageEncryptedCredential as EncryptedCredential,
			KeyRotationResult::SecureStorageKeyRotationResult as KeyRotationResult,
			SecureStorageStruct::SecureStorageSecureStorageStruct,
		},
		SecurityAuditor::SecuritySecurityAuditor as SecurityAuditorType,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	},
	dev_log,
};

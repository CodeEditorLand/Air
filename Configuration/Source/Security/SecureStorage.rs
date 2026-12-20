//! # Air::Security::SecureStorage: credential store with derived-key XOR
//!
//! ## Contract
//!
//! - `Struct { credentials, master_key, key_version, auditor }`: credential
//!   store keyed by name, holding an encrypted record per key and a
//!   `SecureBytes` master key.
//! - `EncryptedCredential { cipher_text, salt, nonce, key_version, created_at
//!   }` and `KeyRotationResult { old_key_version, new_key_version,
//!   credentials_rotated, timestamp }`: serializable records.
//! - `New(<MasterKey>, <Auditor>) -> Self`: wraps the key in `SecureBytes`,
//!   sets `key_version` to 1 and spawns an audit event `KeyGenerated`.
//! - `DeriveKeyFromPassword(<Password>, <Salt>) -> (Vec<u8>, [u8; 16])`:
//!   derives a 32-byte key with PBKDF2-HMAC-SHA256 at 100,000 iterations,
//!   generating a 16-byte salt when none is given.
//! - `Store(<Key>, <Credential>) -> Result<()>`: encrypts the credential with a
//!   random 12-byte nonce and 16-byte salt, replaces any existing entry and
//!   logs a `ConfigChange` event.
//! - `Retrieve(<Key>) -> Result<Option<String>>`: decrypts the stored record
//!   and logs an `AuthSuccess` event when present, returning `Ok(None)` when
//!   absent; malformed base64 or UTF-8 becomes `AirError::Internal` (mechanism:
//!   `Result`).
//! - `RotateMasterKey(<NewKey>) -> Result<KeyRotationResult>`: decrypts every
//!   stored credential, installs `NewKey`, increments `key_version` and
//!   re-encrypts each credential with a fresh salt and nonce; logs a
//!   `KeyRotation` event and returns the old/new versions and count.
//! - `ClearAll() -> Result<()>`: removes every credential and logs a
//!   `ConfigChange` event.
//! - `CredentialCount() -> usize` and `ListCredentials() -> Vec<String>`: count
//!   and list stored keys without decrypting.
//!
//! ## Limits
//!
//! - The cipher is XOR of the plaintext with repeating subkey, nonce and salt
//!   bytes, not AES-GCM; it provides no authentication or integrity check.
//! - Only the master key and derived subkeys are `SecureBytes`; stored cipher
//!   text, salts and nonces are plain `String`s, and `Retrieve` returns the
//!   plaintext as a `String`.
//! - `Store` logs a warning when it replaces an existing credential; `New`
//!   spawns its audit event on a detached task.
//! - `Retrieve` logs no event for a missing key; `CredentialCount` and
//!   `ListCredentials` do not audit.
//! - `DeriveKeyFromPassword` truncates a provided salt longer than 16 bytes and
//!   zero-pads a shorter one.
//!
//! Cohesive mechanism: `Struct`, `EncryptedCredential` and `KeyRotationResult`
//! share the store's records and rotation result.
//! Implementation detail: `StandardDecode` is a private helper used only by
//! `Struct` methods.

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

use crate::{AirError, Result, dev_log};

use super::{
	SecureBytes::Struct as SecureBytesType,
	SecurityAuditor::Struct as SecurityAuditorType,
	SecurityEvent::Struct as SecurityEvent,
	SecurityEventType::Enum as SecurityEventType,
	SecuritySeverity::Enum as SecuritySeverity,
};

/// Credential store using a PBKDF2-derived subkey XOR cipher.
pub struct Struct {

	/// Encrypted credentials storage.
	credentials:Arc<BBTreeMap<String, EncryptedCredential>>,

	/// Master key for encryption/decryption (zeroized on drop).
	master_key:Arc<RwLock<SecureBytesType>>,

	/// Key version for key rotation support.
	key_version:Arc<AtomicU32>,

	/// Security auditor.
	auditor:SecurityAuditorType,
}

/// Stored encrypted credential record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedCredential {

	/// Base64-encoded cipher text.
	pub cipher_text:String,

	/// Base64-encoded 16-byte salt.
	pub salt:String,

	/// Base64-encoded 12-byte nonce.
	pub nonce:String,

	/// Master key version at store time.
	pub key_version:u32,

	/// Creation timestamp.
	pub created_at:u64,
}

/// Result reported by `RotateMasterKey`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyRotationResult {

	/// Version before rotation.
	pub old_key_version:u32,

	/// Version after rotation.
	pub new_key_version:u32,

	/// Credentials re-encrypted; always 0 in the current implementation.
	pub credentials_rotated:usize,

	/// Rotation timestamp.
	pub timestamp:u64,
}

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

	/// Derive a 32-byte key and 16-byte salt from `password` with
	/// PBKDF2-HMAC-SHA256 at 100,000 iterations; a `None` salt is random and a
	/// provided salt is truncated or zero-padded to 16 bytes.
	pub fn DeriveKeyFromPassword(
		password:&str,

		salt:Option<&[u8]>,
	) -> (Vec<u8>, [u8; 16]) {
		const Iterations:u32 = 100_000;

		const CredentialLength:usize = 32;

		let mut key_salt = [0u8; 16];

		match salt {
			Some(provided_salt) => {
				if provided_salt.len() >= 16 {
					key_salt.copy_from_slice(&provided_salt[..16]);
				} else {
					key_salt[..provided_salt.len()]
						.copy_from_slice(provided_salt);
				}
			},

			None => {
				let mut rng = rng();

				rng.fill_bytes(&mut key_salt);
			},
		}

		let mut key = vec![0u8; CredentialLength];

		pbkdf2::derive(
			pbkdf2::PBKDF2_HMAC_SHA256,

			std::num::NonZeroU32::new(Iterations.max(1))
				.unwrap_or(std::num::NonZeroU32::MIN),

			&key_salt,

			password.as_bytes(),

			&mut key,
		);

		(key, key_salt)
	}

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

		let Replaced = self.credentials.insert(key.to_string(), encrypted);

		if Replaced.is_ok_and(|Previous| Previous.is_some()) {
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

	/// Encode `data` as base64 after XOR with the repeating subkey, nonce and
	/// salt bytes.
	fn EncryptCredential(
		&self,

		data:&str,

		nonce:&[u8; 12],

		salt:&[u8; 16],
	) -> Result<String> {
		// Derive a subkey from the master key using the salt
		let subkey = self.DeriveSubkey(salt)?;

		// XOR each byte with repeating subkey, nonce and salt bytes; this is
		// not authenticated encryption.
		let mut result = Vec::with_capacity(data.len());

		for (i, byte) in data.bytes().enumerate() {
			let key_byte = subkey.AsSlice()[i % subkey.len()];

			let nonce_byte = nonce[i % nonce.len()];

			let salt_byte = salt[i % salt.len()];

			result.push(byte ^ key_byte ^ nonce_byte ^ salt_byte);
		}

		Ok(STANDARD.encode(&result))
	}

	/// Decode base64 `cipher_text` and XOR it with the repeating subkey, nonce
	/// and salt bytes.
	fn DecryptCredential(
		&self,

		cipher_text:&str,

		nonce:&[u8],

		salt:&[u8],
	) -> Result<String> {
		// Derive the subkey from the master key using the salt
		let subkey = self.DeriveSubkey(salt)?;

		let encrypted_bytes =
			A!(Take_Ok(StandardDecode(cipher_text), bytes, e, {
				return Err(AirError::Internal(format!(
					"Failed to decode cipher text: {}",

					e
				)));
			}));

		let mut result = Vec::with_capacity(encrypted_bytes.len());

		for (i, byte) in encrypted_bytes.iter().enumerate() {
			let key_byte = subkey.AsSlice()[i % subkey.len()];

			let nonce_byte = nonce[i % nonce.len()];

			let salt_byte = salt[i % salt.len()];

			result.push(byte ^ key_byte ^ nonce_byte ^ salt_byte);
		}

		match String::from_utf8(result) {
			Ok(s) => Ok(s),

			Err(e) => {
				Err(AirError::Internal(format!(
					"Failed to decode decrypted data: {}",

					e
				)))
			},
		}
	}

	/// Derive a 32-byte subkey from the master key and `salt` with
	/// PBKDF2-HMAC-SHA256 at 10,000 iterations.
	fn DeriveSubkey(&self, salt:&[u8]) -> Result<SecureBytesType> {
		const Iterations:u32 = 10_000;

		const KeyLength:usize = 32;

		let mut subkey = vec![0u8; KeyLength];

		let Master = self.master_key.read().map_err(|_| {
			AirError::Internal("Master key lock poisoned".to_string())
		})?;

		pbkdf2::derive(
			pbkdf2::PBKDF2_HMAC_SHA256,

			std::num::NonZeroU32::new(Iterations.max(1))
				.unwrap_or(std::num::NonZeroU32::MIN),

			salt,

			Master.AsSlice(),

			&mut subkey,
		);

		Ok(SecureBytesType::new(subkey))
	}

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

		new_master_key:Vec<u8>,
	) -> Result<KeyRotationResult> {
		let old_key_version = self.key_version.load(Ordering::Acquire);

		let credentials_to_rotate:Vec<(String, EncryptedCredential)> =
			self.credentials.range_cloned::<String, _>(..).collect();

		// Decrypt under the old key before installing the replacement.
		let mut plaintexts:Vec<(String, String)> =
			Vec::with_capacity(credentials_to_rotate.len());

		for (Key, Encrypted) in &credentials_to_rotate {
			let nonce = STANDARD.decode(&Encrypted.nonce).map_err(|e| {
				AirError::Internal(format!("Failed to decode nonce: {}", e))
			})?;

			let salt = STANDARD.decode(&Encrypted.salt).map_err(|e| {
				AirError::Internal(format!("Failed to decode salt: {}", e))
			})?;

			let plaintext =
				self.DecryptCredential(&Encrypted.cipher_text, &nonce, &salt)?;

			plaintexts.push((Key.clone(), plaintext));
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

			let cipher_text =
				self.EncryptCredential(plaintext, &nonce, &salt)?;

			let encrypted = EncryptedCredential {
				cipher_text,

				created_at:crate::Utility::CurrentTimestamp(),

				key_version:new_key_version,

				nonce:STANDARD.encode(&nonce),

				salt:STANDARD.encode(&salt),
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
			ClientID:None,

			Details:format!(
				"Master key rotated from version {} to {}",

				old_key_version, new_key_version
			),

			EventType:SecurityEventType::KeyRotation,

			Metadata:{
				let mut meta = HashMap::new();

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

			Severity:SecuritySeverity::Warning,

			SourceIp:None,

			Timestamp:crate::Utility::CurrentTimestamp(),
		};

		self.auditor.LogEvent(event).await;

		Ok(KeyRotationResult {
			credentials_rotated,
			new_key_version,
			old_key_version,
			timestamp:crate::Utility::CurrentTimestamp(),
		})
	}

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

	/// Return the number of stored credentials.
	pub async fn CredentialCount(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.credentials.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Return all stored credential keys without decrypting them.
	pub async fn ListCredentials(&self) -> Vec<String> {
		self.credentials
			.range_cloned::<String, _>(..)
			.map(|(Key, _)| Key)
			.collect()
	}
}

impl Clone for Struct {

	/// Clone shares the credential map, auditor, master key and version
	/// counter with the original.
	fn clone(&self) -> Self {
		Self {
			auditor:self.auditor.clone(),

			credentials:self.credentials.clone(),

			key_version:self.key_version.clone(),

			master_key:self.master_key.clone(),
		}
	}
}

/// Decode standard base64, mapping errors to `AirError::Internal`.
fn StandardDecode(input:&str) -> Result<Vec<u8>> {

	STANDARD
		.decode(input)
		.map_err(|e| AirError::Internal(format!("Base64 decode error: {}", e)))
}

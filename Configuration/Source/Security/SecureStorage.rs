//! # LibraryAir::Security::SecureStorage: credential store with derived-key XOR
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

#[path = "SecureStorage/SecureStorageStruct.rs"]
pub mod SecureStorageStruct;

#[path = "SecureStorage/EncryptedCredential.rs"]
pub mod EncryptedCredential;

#[path = "SecureStorage/KeyRotationResult.rs"]
pub mod KeyRotationResult;

#[path = "SecureStorage/StandardDecode.rs"]
pub mod StandardDecode;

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

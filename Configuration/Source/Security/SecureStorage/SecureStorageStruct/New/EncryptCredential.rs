//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::New::EncryptCredential: encode `data` as base64 after XOR with the repeating subkey, nonce and salt bytes

impl SecureStorageSecureStorageStruct {
	/// Encode `data` as base64 after XOR with the repeating subkey, nonce and
	/// salt bytes.
	pub fn EncryptCredential(
		&self,

		data: &str,

		nonce: &[u8; 12],

		salt: &[u8; 16],
	) -> Result<String> {
		// Derive a subkey from the master key using the salt
		let subkey = self.DeriveSubkey(salt)?;

		// XOR each byte with repeating subkey, nonce and salt bytes; this is
		// not authenticated encryption.
		let mut result = Vec::with_capacity(data.len());

		for (i, byte) in data.bytes().enumerate() {
			result.push(
				byte ^ subkey.AsSlice()[i % subkey.len()]
					^ nonce[i % nonce.len()]
					^ salt[i % salt.len()],
			);
		}

		Ok(STANDARD.encode(&result))
	}
}

use std::sync::{
	Arc,
	RwLock,
	atomic::{AtomicU32, Ordering},
};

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

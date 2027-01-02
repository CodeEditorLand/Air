//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::New::DecryptCredential: decode base64 `cipher_text` and XOR it with the repeating subkey, nonce and salt bytes

impl SecureStorageSecureStorageStruct {
	/// Decode base64 `cipher_text` and XOR it with the repeating subkey, nonce
	/// and salt bytes.
	pub fn DecryptCredential(
		&self,

		cipher_text: &str,

		nonce: &[u8],

		salt: &[u8],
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
			result.push(
				byte ^ subkey.AsSlice()[i % subkey.len()]
					^ nonce[i % nonce.len()]
					^ salt[i % salt.len()],
			);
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
		SecureStorage::{
			SecureStorageStruct::SecureStorageSecureStorageStruct,
			StandardDecode::Fn as StandardDecode,
		},
		SecurityAuditor::SecuritySecurityAuditor as SecurityAuditorType,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	},
	dev_log,
};

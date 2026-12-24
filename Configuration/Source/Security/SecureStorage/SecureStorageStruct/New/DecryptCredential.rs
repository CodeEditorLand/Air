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
use crate::Security::SecureStorage::StandardDecode::Fn as StandardDecode;
use crate::Security::SecureStorage::SecureStorageStruct::Struct;

impl Struct {
	/// Decode base64 `cipher_text` and XOR it with the repeating subkey, nonce
	/// and salt bytes.
	pub fn DecryptCredential(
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

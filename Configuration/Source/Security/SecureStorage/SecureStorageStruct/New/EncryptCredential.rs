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

impl Struct {
	/// Encode `data` as base64 after XOR with the repeating subkey, nonce and
	/// salt bytes.
	pub fn EncryptCredential(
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
			result.push(
				byte ^ subkey.AsSlice()[i % subkey.len()]
					^ nonce[i % nonce.len()]
					^ salt[i % salt.len()],
			);
		}

		Ok(STANDARD.encode(&result))
	}
}

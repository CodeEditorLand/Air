impl Struct {
	/// Derive a 32-byte key and 16-byte salt from `password` with
	/// PBKDF2-HMAC-SHA256 at 100,000 iterations; a `None` salt is random and a
	/// provided salt is truncated or zero-padded to 16 bytes.
	pub fn DeriveKeyFromPassword(
		password:&str,

		salt:Option<&[u8]>,
	) -> (Vec<u8>, [u8; 16]) {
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
			std::num::NonZeroU32::new(
				{
					let Eliminated:u32 = 100_000;

					Eliminated
				}
				.max(1),
			)
			.unwrap_or(std::num::NonZeroU32::MIN),
			&key_salt,
			password.as_bytes(),
			&mut key,
		);

		(key, key_salt)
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

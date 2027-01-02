//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::New::DeriveKeyFromPassword: derive a 32-byte key and 16-byte salt from `password` with PBKDF2-HMAC-SHA256 at 100,000 iterations; a `None` salt is random and a provided salt is truncated or zero-padded to 16 bytes

impl SecureStorageSecureStorageStruct {
	/// Derive a 32-byte key and 16-byte salt from `password` with
	/// PBKDF2-HMAC-SHA256 at 100,000 iterations; a `None` salt is random and a
	/// provided salt is truncated or zero-padded to 16 bytes.
	pub fn DeriveKeyFromPassword(
		password: &str,

		salt: Option<&[u8]>,
	) -> (Vec<u8>, [u8; 16]) {
		const CredentialLength: usize = 32;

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
					let Eliminated: u32 = 100_000;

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

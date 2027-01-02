//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::Derive::DeriveSubkey: derive a 32-byte subkey from the master key and `salt` with PBKDF2-HMAC-SHA256 at 10,000 iterations

impl SecureStorageSecureStorageStruct {
	/// Derive a 32-byte subkey from the master key and `salt` with
	/// PBKDF2-HMAC-SHA256 at 10,000 iterations.
	pub fn DeriveSubkey(&self, salt: &[u8]) -> Result<SecureBytesType> {
		const KeyLength: usize = 32;

		let mut subkey = vec![0u8; KeyLength];

		let Master = self.master_key.read().map_err(|_| {
			AirError::Internal("Master key lock poisoned".to_string())
		})?;

		pbkdf2::derive(
			pbkdf2::PBKDF2_HMAC_SHA256,
			std::num::NonZeroU32::new(
				{
					let Eliminated: u32 = 10_000;

					Eliminated
				}
				.max(1),
			)
			.unwrap_or(std::num::NonZeroU32::MIN),
			salt,
			Master.AsSlice(),
			&mut subkey,
		);

		Ok(SecureBytesType::new(subkey))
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

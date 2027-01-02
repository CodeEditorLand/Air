//! # LibraryAir::Security::SecureStorage::EncryptedCredential: stored encrypted credential record

/// Stored encrypted credential record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecureStorageEncryptedCredential {
	/// Base64-encoded cipher text.
	pub cipher_text: String,

	/// Base64-encoded 16-byte salt.
	pub salt: String,

	/// Base64-encoded 12-byte nonce.
	pub nonce: String,

	/// Master key version at store time.
	pub key_version: u32,

	/// Creation timestamp.
	pub created_at: u64,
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
		SecurityAuditor::SecuritySecurityAuditor as SecurityAuditorType,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	},
	dev_log,
};

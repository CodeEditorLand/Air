//! # LibraryAir::Security::SecureStorage::KeyRotationResult: result reported by `RotateMasterKey`

/// Result reported by `RotateMasterKey`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecureStorageKeyRotationResult {
	/// Version before rotation.
	pub old_key_version: u32,

	/// Version after rotation.
	pub new_key_version: u32,

	/// Credentials re-encrypted; always 0 in the current implementation.
	pub credentials_rotated: usize,

	/// Rotation timestamp.
	pub timestamp: u64,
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

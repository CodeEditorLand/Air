//! # LibraryAir::Security::SecureStorage::StandardDecode: decode standard base64, mapping errors to `AirError::Internal`

/// Decode standard base64, mapping errors to `AirError::Internal`.
pub fn Fn(input: &str) -> Result<Vec<u8>> {
	STANDARD
		.decode(input)
		.map_err(|e| AirError::Internal(format!("Base64 decode error: {}", e)))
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

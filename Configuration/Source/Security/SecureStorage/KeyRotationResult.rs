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

/// Result reported by `RotateMasterKey`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Version before rotation.
	pub old_key_version:u32,

	/// Version after rotation.
	pub new_key_version:u32,

	/// Credentials re-encrypted; always 0 in the current implementation.
	pub credentials_rotated:usize,

	/// Rotation timestamp.
	pub timestamp:u64,
}

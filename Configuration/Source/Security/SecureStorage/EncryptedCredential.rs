/// Stored encrypted credential record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Base64-encoded cipher text.
	pub cipher_text:String,

	/// Base64-encoded 16-byte salt.
	pub salt:String,

	/// Base64-encoded 12-byte nonce.
	pub nonce:String,

	/// Master key version at store time.
	pub key_version:u32,

	/// Creation timestamp.
	pub created_at:u64,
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

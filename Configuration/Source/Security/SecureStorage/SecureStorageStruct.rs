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
use crate::Security::SecureStorage::EncryptedCredential::Struct as EncryptedCredential;

#[path = "SecureStorageStruct/New.rs"]
pub mod New;

#[path = "SecureStorageStruct/Derive.rs"]
pub mod Derive;

/// Credential store using a PBKDF2-derived subkey XOR cipher.
pub struct Struct {
	/// Encrypted credentials storage.
	credentials:Arc<BBTreeMap<String, EncryptedCredential>>,

	/// Master key for encryption/decryption (zeroized on drop).
	master_key:Arc<RwLock<SecureBytesType>>,

	/// Key version for key rotation support.
	key_version:Arc<AtomicU32>,

	/// Security auditor.
	auditor:SecurityAuditorType,
}

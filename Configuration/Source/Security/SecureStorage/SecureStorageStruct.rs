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

use crate::{
	AirError,
	Result,
	Security::{
		SecureBytes::Struct as SecureBytesType,
		SecureStorage::EncryptedCredential::Struct as EncryptedCredential,
		SecurityAuditor::Struct as SecurityAuditorType,
		SecurityEvent::Struct as SecurityEvent,
		SecurityEventType::Enum as SecurityEventType,
		SecuritySeverity::Enum as SecuritySeverity,
	},
	dev_log,
};

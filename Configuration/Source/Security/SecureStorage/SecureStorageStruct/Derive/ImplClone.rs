//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::Derive::ImplClone: clone shares the credential map, auditor, master key and version counter with the original

impl Clone for SecureStorageSecureStorageStruct {
	/// Clone shares the credential map, auditor, master key and version
	/// counter with the original.
	fn clone(&self) -> Self {
		Self {
			auditor: self.auditor.clone(),

			credentials: self.credentials.clone(),

			key_version: self.key_version.clone(),

			master_key: self.master_key.clone(),
		}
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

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
use crate::Security::SecureStorage::SecureStorageStruct::Struct;

impl Struct {
	/// Return all stored credential keys without decrypting them.
	pub async fn ListCredentials(&self) -> Vec<String> {
		self.credentials
			.range_cloned::<String, _>(..)
			.map(|(Key, _)| Key)
			.collect()
	}
}

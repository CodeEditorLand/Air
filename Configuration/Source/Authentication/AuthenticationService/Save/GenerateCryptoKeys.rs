use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use chrono::Utc;
use tokio::sync::Mutex;
use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use ring::{aead, rand::SecureRandom};
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Authentication::AuthSession;
use crate::Authentication::CredentialsStore::Struct as CredentialsStore;
use crate::Authentication::CryptoKeys::Struct as CryptoKeys;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::Authentication::AuthenticationService::Struct;

impl Struct {
	/// Generate cryptographic keys
	fn GenerateCryptoKeys() -> Result<CryptoKeys> {
		// Generate signing key
		let Rng = ring::rand::SystemRandom::new();

		let Pkcs8Bytes = ring::signature::Ed25519KeyPair::generate_pkcs8(&Rng)
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to generate signing key: {}",
					e
				))
			})?;

		let SigningKey =
			ring::signature::Ed25519KeyPair::from_pkcs8(Pkcs8Bytes.as_ref())
				.map_err(|e| {
					AirError::Authentication(format!(
						"Failed to load signing key: {}",
						e
					))
				})?;

		// Generate encryption key
		let mut EncryptionKey = [0u8; 32];

		ring::rand::SystemRandom::new()
			.fill(&mut EncryptionKey)
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to generate encryption key: {}",
					e
				))
			})
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to generate encryption key: {}",
					e
				))
			})?;

		Ok(CryptoKeys { EncryptionKey, SigningKey })
	}
}

//! # Authentication::AuthenticationService::Save::GenerateCryptoKeys: generate the Ed25519 signing key and AES-256 encryption key

impl AuthenticationAuthenticationService {
	/// Generate cryptographic keys
	pub(in crate::Authentication::AuthenticationService) fn GenerateCryptoKeys()
	-> Result<CryptoKeys> {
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

use std::sync::Arc;

use chrono::Utc;
use tokio::sync::Mutex;
use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use ring::{aead, rand::SecureRandom};

use crate::{
	AirError,
	Authentication::{
		AuthSession,
		AuthenticationService::AuthenticationAuthenticationService,
		CredentialsStore::AuthenticationCredentialsStore as CredentialsStore,
		CryptoKeys::AuthenticationCryptoKeys as CryptoKeys,
	},
	Configuration::ConfigurationManager,
	Result,
	Utility,
	dev_log,
};

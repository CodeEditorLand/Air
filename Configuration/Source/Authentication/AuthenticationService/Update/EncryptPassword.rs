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
	/// Encrypt password
	async fn EncryptPassword(&self, Password:&str) -> Result<String> {
		let CryptoKeys = self.CryptoKeys.lock().await;

		// Use AES-256-GCM via ring::aead. Prefix nonce to ciphertext and base64
		// encode.
		let UnboundKey = aead::UnboundKey::new(
			&aead::AES_256_GCM,
			&CryptoKeys.EncryptionKey,
		)
		.map_err(|e| {
			AirError::Authentication(format!(
				"Failed to create AEAD key: {:?}",
				e
			))
		})?;

		let LessSafe = aead::LessSafeKey::new(UnboundKey);

		let mut NonceBytes = [0u8; 12];

		ring::rand::SystemRandom::new().fill(&mut NonceBytes).map_err(|e| {
			AirError::Authentication(format!(
				"Failed to generate nonce: {:?}",
				e
			))
		})?;

		let Nonce = aead::Nonce::assume_unique_for_key(NonceBytes);

		let mut InOut = Password.as_bytes().to_vec();

		// Reserve space for tag
		InOut.extend_from_slice(&[0u8; 16]); // AES_256_GCM tag length is 16 bytes

		LessSafe
			.seal_in_place_append_tag(Nonce, aead::Aad::empty(), &mut InOut)
			.map_err(|e| {
				AirError::Authentication(format!("Encryption failed: {:?}", e))
			})?;

		// Store nonce + ciphertext
		let mut Out = Vec::with_capacity(NonceBytes.len() + InOut.len());

		Out.extend_from_slice(&NonceBytes);

		Out.extend_from_slice(&InOut);

		Ok(URL_SAFE.encode(&Out))
	}
}

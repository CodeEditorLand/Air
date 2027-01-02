//! # Authentication::AuthenticationService::Update::DecryptPassword: decode the nonce and AES-256-GCM decrypt a stored password

impl AuthenticationAuthenticationService {
	/// Decrypt password
	pub(in crate::Authentication::AuthenticationService) async fn DecryptPassword(
		&self,

		EncryptedPassword: &str,
	) -> Result<String> {
		let CryptoKeys = self.CryptoKeys.lock().await;

		let Data = URL_SAFE.decode(EncryptedPassword).map_err(|e| {
			AirError::Authentication(format!(
				"Failed to decode password: {}",
				e
			))
		})?;

		if Data.len() < 12 + aead::AES_256_GCM.tag_len() {
			return Err(AirError::Authentication(
				"Encrypted data too short".to_string(),
			));
		}

		let (NonceBytes, CipherBytes) = Data.split_at(12);

		let mut NonceArr = [0u8; 12];

		NonceArr.copy_from_slice(&NonceBytes[0..12]);

		let mut CipherVec = CipherBytes.to_vec();

		String::from_utf8(
			aead::LessSafeKey::new(
				aead::UnboundKey::new(
					&aead::AES_256_GCM,
					&CryptoKeys.EncryptionKey,
				)
				.map_err(|e| {
					AirError::Authentication(format!(
						"Failed to create AEAD key: {:?}",
						e
					))
				})?,
			)
			.open_in_place(
				aead::Nonce::assume_unique_for_key(NonceArr),
				aead::Aad::empty(),
				&mut CipherVec,
			)
			.map_err(|e| {
				AirError::Authentication(format!("Decryption failed: {:?}", e))
			})?
			.to_vec(),
		)
		.map_err(|e| {
			AirError::Authentication(format!(
				"Failed to decode password string: {}",
				e
			))
		})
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

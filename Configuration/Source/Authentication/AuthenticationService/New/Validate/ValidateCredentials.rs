//! # Authentication::AuthenticationService::New::Validate::ValidateCredentials: validate user credentials

impl AuthenticationAuthenticationService {
	/// Validate user credentials
	pub(in crate::Authentication::AuthenticationService::New) async fn ValidateCredentials(
		&self,

		Username: &str,

		Password: &str,

		Provider: &str,
	) -> Result<
		crate::Authentication::AuthSession::Credentials::AuthSessionCredentials,
	> {
		let CredentialsStore = self.Credentials.lock().await;

		let Key = format!("{}:{}", Provider, Username);

		match CredentialsStore.Credentials.get(&Key) {
			Some(Credentials) => {
				let Invalid = AirError::Authentication(
					"Credentials are invalid".to_string(),
				);

				A!(Guard(Credentials.IsValid, Invalid));

				// Decrypt the stored password and compare it in plaintext.
				let DecryptedPassword = self
					.DecryptPassword(&Credentials.EncryptedPassword)
					.await?;

				if DecryptedPassword == Password {
					Ok(Credentials.clone())
				} else {
					Err(AirError::Authentication(
						"Invalid password".to_string(),
					))
				}
			},

			None => Err(AirError::Authentication("User not found".to_string())),
		}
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

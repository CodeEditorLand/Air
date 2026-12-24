use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use chrono::Utc;
use tokio::sync::Mutex;
use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use ring::{aead, rand::SecureRandom};
use crate::AirError;
use crate::Authentication::AuthSession;
use crate::Authentication::CredentialsStore::Struct as CredentialsStore;
use crate::Authentication::CryptoKeys::Struct as CryptoKeys;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::Authentication::AuthenticationService::Struct;

impl Struct {
	/// Validate user credentials
	pub(in crate::Authentication::AuthenticationService::New) async fn ValidateCredentials(
		&self,

		Username:&str,

		Password:&str,

		Provider:&str,
	) -> Result<crate::Authentication::AuthSession::Credentials::Struct> {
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

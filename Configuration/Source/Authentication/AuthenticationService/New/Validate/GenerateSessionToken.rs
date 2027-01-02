//! # Authentication::AuthenticationService::New::Validate::GenerateSessionToken: generate a session token

impl AuthenticationAuthenticationService {
	/// Generate a session token
	pub(in crate::Authentication::AuthenticationService::New) async fn GenerateSessionToken(
		&self,

		Username: &str,

		Provider: &str,
	) -> Result<String> {
		let CryptoKeys = self.CryptoKeys.lock().await;

		let Payload = format!(
			"{}:{}:{}",
			Username,
			Provider,
			Utility::CurrentTimestamp()
		);

		// Sign the payload
		let Signature = CryptoKeys.SigningKey.sign(Payload.as_bytes());

		// Encode token
		let Token = URL_SAFE.encode(format!(
			"{}:{}",
			Payload,
			URL_SAFE.encode(Signature.as_ref())
		));

		Ok(Token)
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

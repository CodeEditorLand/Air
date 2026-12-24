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
	/// Generate a session token
	pub(in crate::Authentication::AuthenticationService::New) async fn GenerateSessionToken(
		&self,

		Username:&str,

		Provider:&str,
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

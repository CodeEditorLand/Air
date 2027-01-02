//! # Authentication::AuthenticationService::Cleanup::SaveCredentialsPeriodically: sync the credentials path then save the credentials store to disk

impl AuthenticationAuthenticationService {
	/// Save credentials periodically
	pub(in crate::Authentication::AuthenticationService) async fn SaveCredentialsPeriodically(
		&self,
	) -> Result<()> {
		self.SyncCredentialsPath().await?;

		let CredentialsStore = self.Credentials.lock().await;

		self.SaveCredentialsStore(&CredentialsStore).await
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

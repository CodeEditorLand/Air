//! # Authentication::AuthenticationService::New::New::SyncCredentialsPath: reload the credentials store when the live `Authentication.CredentialsPath` differs from the loaded store's path

impl AuthenticationAuthenticationService {
	/// Reload the credentials store when the live
	/// `Authentication.CredentialsPath` differs from the loaded store's path.
	///
	/// # Errors
	///
	/// Returns the error from expanding the configured path or from reading
	/// and parsing the credentials file at the new path.
	pub(in crate::Authentication::AuthenticationService) async fn SyncCredentialsPath(
		&self,
	) -> Result<()> {
		let AuthenticationConfig =
			self.AppState.GetConfiguration().await.Authentication.clone();

		let ConfiguredPath = ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
			&AuthenticationConfig.CredentialsPath,
		)?;

		let ConfiguredPathString = ConfiguredPath.display().to_string();

		let mut Store = self.Credentials.lock().await;

		if Store.FilePath != ConfiguredPathString {
			*Store = Self::LoadCredentialsStore(&ConfiguredPath).await?;

			dev_log!(
				"lifecycle",
				"[Authentication] Credentials path updated to {}",
				ConfiguredPathString
			);
		}

		Ok(())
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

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
	/// Reload the credentials store when the live
	/// `Authentication.CredentialsPath` differs from the loaded store's path.
	///
	/// # Errors
	///
	/// Returns the error from expanding the configured path or from reading
	/// and parsing the credentials file at the new path.
	async fn SyncCredentialsPath(&self) -> Result<()> {
		let AuthenticationConfig =
			self.AppState.GetConfiguration().await.Authentication.clone();

		let ConfiguredPath = ConfigurationManager::Struct::ExpandPath(
			&AuthenticationConfig.CredentialsPath,
		)?;

		let ConfiguredPathString = ConfiguredPath.display().to_string();

		let mut Store = self.Credentials.lock().await;

		if Store.FilePath != ConfiguredPathString {
			let NewStore = Self::LoadCredentialsStore(&ConfiguredPath).await?;

			*Store = NewStore;

			dev_log!(
				"lifecycle",
				"[Authentication] Credentials path updated to {}",
				ConfiguredPathString
			);
		}

		Ok(())
	}
}

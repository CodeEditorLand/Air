//! # Authentication::AuthenticationService::New::New::New: create a new authentication service

impl AuthenticationAuthenticationService {
	/// Create a new authentication service.
	///
	/// # Errors
	///
	/// Returns the error from credentials path expansion, or
	/// `AirError::Authentication` when the credentials file cannot be read or
	/// parsed, key generation fails, or the service status update fails.
	pub async fn New(
		AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,
	) -> Result<Self> {
		let AuthenticationConfig =
			AppState.GetConfiguration().await.Authentication.clone();

		// Expand credentials path
		let CredentialsPath = ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
			&AuthenticationConfig.CredentialsPath,
		)?;

		// Load or create credentials store
		let CredentialsStore =
			Self::LoadCredentialsStore(&CredentialsPath).await?;

		// Generate cryptographic keys
		let CryptoKeys = Self::GenerateCryptoKeys()?;

		let Service = Self {
			AeadAlgo: &aead::AES_256_GCM,

			AppState,

			Credentials: Arc::new(Mutex::new(CredentialsStore)),

			CryptoKeys: Arc::new(Mutex::new(CryptoKeys)),

			Sessions: Arc::new(BBTreeMap::new()),

			BackgroundTask: Arc::new(Mutex::new(None)),
		};

		// Initialize service status
		A!(Authentication(
			Service
				.AppState
				.UpdateServiceStatus(
					"authentication",

					crate::ApplicationState::ServiceStatus::ApplicationStateServiceStatus::Running,
				)
				.await
		))?;

		Ok(Service)
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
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

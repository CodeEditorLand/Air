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
	/// Authenticate a user and return a signed session token.
	///
	/// # Errors
	///
	/// Returns `AirError::Authentication` for empty input, missing or invalid
	/// credentials, a wrong password, or token generation failure.
	pub async fn AuthenticateUser(
		&self,

		Username:String,

		Password:String,

		Provider:String,
	) -> Result<String> {
		// Validate input
		if Username.is_empty() || Password.is_empty() || Provider.is_empty() {
			return Err(AirError::Authentication(
				"Invalid authentication parameters".to_string(),
			));
		}

		// Pick up a credentials-path change before reading the store.
		self.SyncCredentialsPath().await?;

		// Check credentials
		let _UserCredentials =
			self.ValidateCredentials(&Username, &Password, &Provider).await?;

		// Generate session token
		let Token = self.GenerateSessionToken(&Username, &Provider).await?;

		// Create session
		let SessionID = Utility::GenerateRequestID();

		let TokenExpirationHours = self
			.AppState
			.GetConfiguration()
			.await
			.Authentication
			.TokenExpirationHours;

		let Session = AuthSession::Struct {
			CreatedAt:chrono::Utc::now(),

			ExpiresAt:chrono::Utc::now()
				+ chrono::Duration::hours(TokenExpirationHours as i64),

			IsValid:true,

			Provider:Provider.clone(),

			SessionID,

			Token:Token.clone(),

			UserID:Username.clone(),
		};

		// Store session
		{
			let _ = self.Sessions.insert(Session.SessionID.clone(), Session);
		}

		// Update credentials usage
		self.UpdateCredentialsUsage(&Username, &Provider).await?;

		Ok(Token)
	}
}

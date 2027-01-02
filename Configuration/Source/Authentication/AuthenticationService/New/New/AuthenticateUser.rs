//! # Authentication::AuthenticationService::New::New::AuthenticateUser: authenticate a user and return a signed session token

impl AuthenticationAuthenticationService {
	/// Authenticate a user and return a signed session token.
	///
	/// # Errors
	///
	/// Returns `AirError::Authentication` for empty input, missing or invalid
	/// credentials, a wrong password, or token generation failure.
	pub async fn AuthenticateUser(
		&self,

		Username: String,

		Password: String,

		Provider: String,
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

		let AuthConfig =
			self.AppState.GetConfiguration().await.Authentication.clone();

		let TokenExpirationHours = AuthConfig.TokenExpirationHours;

		// Enforce the configured concurrent-session cap; expired sessions are
		// pruned first so they do not count against it.
		self.CleanupExpiredSessions().await;

		let mut ActiveSessions = 0usize;

		let _ = self.Sessions.scan::<String, ()>(.., |_, _| {
			ActiveSessions += 1;

			std::ops::ControlFlow::Continue(())
		});

		if ActiveSessions >= AuthConfig.MaxSessions as usize {
			return Err(AirError::Authentication(format!(
				"Maximum concurrent sessions ({}) reached",
				AuthConfig.MaxSessions
			)));
		}

		let Session = AuthSession::AuthenticationAuthSession {
			CreatedAt: chrono::Utc::now(),

			ExpiresAt: chrono::Utc::now()
				+ chrono::Duration::hours(TokenExpirationHours as i64),

			IsValid: true,

			Provider: Provider.clone(),

			SessionID,

			Token: Token.clone(),

			UserID: Username.clone(),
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

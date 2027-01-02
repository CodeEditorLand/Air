//! # Authentication::AuthenticationService::Save::BackgroundTask: background task for session cleanup

impl AuthenticationAuthenticationService {
	/// Background task for session cleanup
	pub(super) async fn BackgroundTask(&self) {
		let mut Interval =
			tokio::time::interval(tokio::time::Duration::from_secs(300)); // 5 minutes

		loop {
			Interval.tick().await;

			// Clean up expired sessions
			self.CleanupExpiredSessions().await;

			// Save credentials periodically
			match self.SaveCredentialsPeriodically().await {
				Err(E) => {
					dev_log!(
						"lifecycle",
						"error: [Authentication] Failed to save credentials: \
						 {}",
						E
					);
				},

				Ok(_) => {},
			}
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

//! # Authentication::AuthenticationService::Cleanup::CleanupExpiredSessions: clean up expired sessions

impl AuthenticationAuthenticationService {
	/// Clean up expired sessions
	pub(in crate::Authentication::AuthenticationService) async fn CleanupExpiredSessions(
		&self,
	) {
		let Now = Utc::now();

		let mut Expired: Vec<String> = Vec::new();

		let _ = self.Sessions.scan::<String, ()>(.., |Key, Session| {
			if !(Session.ExpiresAt > Now && Session.IsValid) {
				Expired.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Key in Expired {
			self.Sessions.remove(&Key);
		}

		dev_log!("lifecycle", "[Authentication] Cleaned up expired sessions");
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

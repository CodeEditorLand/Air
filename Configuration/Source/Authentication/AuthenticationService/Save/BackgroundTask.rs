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
	/// Background task for session cleanup
	async fn BackgroundTask(&self) {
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

//! # Authentication::AuthenticationService::Cleanup::StopBackgroundTasks: stop background tasks: aborts the loop started by `StartBackgroundTasks`, if any

impl AuthenticationAuthenticationService {
	/// Stop background tasks: aborts the loop started by
	/// `StartBackgroundTasks`, if any.
	pub async fn StopBackgroundTasks(&self) {
		dev_log!("lifecycle", "[Authentication] Stopping background tasks");

		if let Some(Handle) = self.BackgroundTask.lock().await.take() {
			Handle.abort();

			dev_log!("lifecycle", "[Authentication] Background task cancelled");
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

//! # Authentication::AuthenticationService::Cleanup::ImplClone: `Clone` for `AuthenticationAuthenticationService`

impl Clone for AuthenticationAuthenticationService {
	fn clone(&self) -> Self {
		Self {
			AeadAlgo: self.AeadAlgo,

			AppState: self.AppState.clone(),

			BackgroundTask: self.BackgroundTask.clone(),

			Credentials: self.Credentials.clone(),

			CryptoKeys: self.CryptoKeys.clone(),

			Sessions: self.Sessions.clone(),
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

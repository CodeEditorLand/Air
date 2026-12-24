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
	/// Update credentials usage timestamp
	async fn UpdateCredentialsUsage(
		&self,

		Username:&str,

		Provider:&str,
	) -> Result<()> {
		let mut CredentialsStore = self.Credentials.lock().await;

		match CredentialsStore
			.Credentials
			.get_mut(&format!("{}:{}", Provider, Username))
		{
			Some(Credentials) => {
				Credentials.LastUsed = Utc::now();
			},

			None => {},
		}

		// Save updated credentials
		self.SaveCredentialsStore(&CredentialsStore).await?;

		Ok(())
	}
}

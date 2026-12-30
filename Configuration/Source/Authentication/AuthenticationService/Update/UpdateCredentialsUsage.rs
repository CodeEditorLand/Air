impl Struct {

	/// Update credentials usage timestamp
	pub(in crate::Authentication::AuthenticationService) async fn UpdateCredentialsUsage(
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use chrono::Utc;

use tokio::sync::Mutex;

use base64::{Engine as _, engine::general_purpose::URL_SAFE};

use ring::{aead, rand::SecureRandom};

use crate::{
	AirError,
	Authentication::{
		AuthSession,
		AuthenticationService::Struct,
		CredentialsStore::Struct as CredentialsStore,
		CryptoKeys::Struct as CryptoKeys,
	},
	Configuration::ConfigurationManager,
	Result,
	Utility,
	dev_log,
};

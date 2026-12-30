impl Struct {

	/// Save credentials periodically
	pub(in crate::Authentication::AuthenticationService) async fn SaveCredentialsPeriodically(
		&self,
	) -> Result<()> {
		self.SyncCredentialsPath().await?;

		let CredentialsStore = self.Credentials.lock().await;

		self.SaveCredentialsStore(&CredentialsStore).await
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

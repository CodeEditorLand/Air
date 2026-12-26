impl Struct {

	/// Load credentials store from file
	pub(in crate::Authentication::AuthenticationService) async fn LoadCredentialsStore(
		FilePath:&std::path::Path,
	) -> Result<CredentialsStore> {
		if FilePath.exists() {
			let Content =
				tokio::fs::read_to_string(FilePath).await.map_err(|e| {
					AirError::Authentication(format!(
						"Failed to read credentials file: {}",

						e
					))
				})?;

			Ok(CredentialsStore {
				Credentials:{
					let Eliminated:HashMap<
						String,
						crate::Authentication::AuthSession::Credentials::Struct,
					> = serde_json::from_str(&Content).map_err(|e| {
						AirError::Authentication(format!(
							"Failed to parse credentials file: {}",

							e
						))
					})?;

					Eliminated
				},
				FilePath:A!(FilePath |> Lossy),
			})
		} else {
			// Create new credentials store
			Ok(CredentialsStore {
				Credentials:HashMap::new(),
				FilePath:A!(FilePath |> Lossy),
			})
		}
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

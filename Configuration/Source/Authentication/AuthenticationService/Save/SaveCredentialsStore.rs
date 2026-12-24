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
	/// Save credentials store to file
	async fn SaveCredentialsStore(
		&self,

		Store:&CredentialsStore,
	) -> Result<()> {
		let Content = serde_json::to_string_pretty(&Store.Credentials)
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to serialize credentials: {}",
					e
				))
			})?;

		// Create directory if it doesn't exist
		match std::path::Path::new(&Store.FilePath).parent() {
			Some(Parent) => {
				tokio::fs::create_dir_all(Parent).await.map_err(|e| {
					AirError::Authentication(format!(
						"Failed to create credentials directory: {}",
						e
					))
				})?;

				tokio::fs::write(&Store.FilePath, Content).await.map_err(
					|e| {
						AirError::Authentication(format!(
							"Failed to write credentials file: {}",
							e
						))
					},
				)?;

				Ok(())
			},

			None => {
				Err(AirError::Authentication(
					"Invalid file path - no parent directory".to_string(),
				))
			},
		}
	}
}

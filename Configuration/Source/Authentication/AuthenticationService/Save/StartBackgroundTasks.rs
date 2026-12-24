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
	/// Start background tasks.
	///
	/// # Errors
	///
	/// Currently always returns `Ok`; the spawned task is detached and its
	/// `JoinHandle` is returned to the caller.
	pub async fn StartBackgroundTasks(
		&self,
	) -> Result<tokio::task::JoinHandle<()>> {
		let Service = self.clone();

		let Handle = tokio::spawn(async move {
			Service.BackgroundTask().await;
		});

		// Keep the abort handle so `StopBackgroundTasks` can cancel the loop.
		*self.BackgroundTask.lock().await = Some(Handle.abort_handle());

		Ok(Handle)
	}
}

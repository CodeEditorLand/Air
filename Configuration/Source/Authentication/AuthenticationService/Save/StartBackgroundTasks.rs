//! # Authentication::AuthenticationService::Save::StartBackgroundTasks: spawn the session-cleanup background task and keep its abort handle

impl AuthenticationAuthenticationService {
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

		let Handle = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				Service.BackgroundTask().await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		// Keep the abort handle so `StopBackgroundTasks` can cancel the loop.
		*self.BackgroundTask.lock().await = Some(Handle.abort_handle());

		Ok(Handle)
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

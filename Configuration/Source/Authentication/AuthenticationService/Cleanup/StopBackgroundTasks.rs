impl Struct {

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

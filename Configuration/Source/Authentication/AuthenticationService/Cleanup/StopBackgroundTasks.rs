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

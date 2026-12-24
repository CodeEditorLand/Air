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

impl Clone for Struct {
	fn clone(&self) -> Self {
		Self {
			AeadAlgo:self.AeadAlgo,

			AppState:self.AppState.clone(),

			BackgroundTask:self.BackgroundTask.clone(),

			Credentials:self.Credentials.clone(),

			CryptoKeys:self.CryptoKeys.clone(),

			Sessions:self.Sessions.clone(),
		}
	}
}

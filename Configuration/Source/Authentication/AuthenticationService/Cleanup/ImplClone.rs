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

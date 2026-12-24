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
	/// Clean up expired sessions
	async fn CleanupExpiredSessions(&self) {
		let Now = Utc::now();

		let mut Expired:Vec<String> = Vec::new();

		let _ = self.Sessions.scan::<String, ()>(.., |Key, Session| {
			if !(Session.ExpiresAt > Now && Session.IsValid) {
				Expired.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Key in Expired {
			self.Sessions.remove(&Key);
		}

		dev_log!("lifecycle", "[Authentication] Cleaned up expired sessions");
	}
}

//! # Authentication::AuthenticationService: the authentication lifecycle
//!
//! ## Contract
//!
//! - `AuthenticationService::New(AppState:
//!   Arc<ApplicationState::ApplicationStateApplicationState>) -> Result<Self>`:
//!   expands the configured credentials path, loads or creates the credentials
//!   store, generates an Ed25519 signing key and a 32-byte AES-256-GCM
//!   encryption key, creates the session map and marks the `authentication`
//!   service `Running`.
//! - `AuthenticateUser(Username, Password, Provider) -> Result<String>`:
//!   refuses empty input, missing or invalid credentials, returns a URL-safe
//!   base64 token, inserts an expiring session into `Sessions` and updates
//!   `LastUsed`.
//! - `SyncCredentialsPath(&self) -> Result<()>`: re-reads the live
//!   `Authentication.CredentialsPath` and reloads the credentials store when
//!   the configured path changed.
//! - `StartBackgroundTasks() -> Result<JoinHandle<()>>`: spawns a 300-second
//!   loop that removes expired or invalid sessions and saves the credentials
//!   store.
//! - `MUST` key sessions in `Sessions` by `SessionID` and credentials in
//!   `CredentialsStore` by `"{Provider}:{Username}"`.
//! - Refuses credential, crypto, file and serialization failures with
//!   `AirError::Authentication` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `StopBackgroundTasks` aborts the task spawned by `StartBackgroundTasks`
//!   through the stored `AbortHandle`.
//! - Signing and encryption keys are generated in memory and never persisted;
//!   credentials are stored as plain JSON at `FilePath`.
//! - `Sessions` is a shared `Arc<BBTreeMap>`; no transaction spans sessions and
//!   credentials.
//! - `AuthenticateUser` and the periodic save call `SyncCredentialsPath`, so a
//!   credentials-path change takes effect on the next authentication or save;
//!   the store is not hot-swapped while a credentials operation is in flight.
//! - `AuthenticateUser` prunes expired sessions and refuses a new session with
//!   `AirError::Authentication` when `MaxSessions` valid sessions are already
//!   stored.

pub mod New;

pub mod Update;

pub mod Save;

pub mod Cleanup;

/// Authentication service implementation
pub struct AuthenticationAuthenticationService {

	/// Application state
	pub AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

	/// Active sessions
	pub Sessions:Arc<BBTreeMap<String, AuthSession::AuthenticationAuthSession>>,

	/// Credentials storage
	pub Credentials:Arc<Mutex<CredentialsStore>>,

	/// Cryptographic keys
	pub CryptoKeys:Arc<Mutex<CryptoKeys>>,

	/// AEAD algorithm for encryption/decryption
	pub AeadAlgo:&'static aead::Algorithm,

	/// Abort handle of the background task spawned by `StartBackgroundTasks`
	pub BackgroundTask:Arc<Mutex<Option<tokio::task::AbortHandle>>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use chrono::Utc;
use tokio::sync::Mutex;
use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use ring::{aead, rand::SecureRandom};

use crate::{
	AirError,
	Authentication::{
		AuthSession,
		CredentialsStore::AuthenticationCredentialsStore as CredentialsStore,
		CryptoKeys::AuthenticationCryptoKeys as CryptoKeys,
	},
	Configuration::ConfigurationManager,
	Result,
	Utility,
	dev_log,
};

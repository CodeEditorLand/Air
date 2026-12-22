//! # Authentication::AuthenticationService: the authentication lifecycle
//!
//! ## Contract
//!
//! - `AuthenticationService::New(AppState: Arc<ApplicationState::Struct>) ->
//!   Result<Self>`: expands the configured credentials path, loads or creates
//!   the credentials store, generates an Ed25519 signing key and a 32-byte
//!   AES-256-GCM encryption key, creates the session map and marks the
//!   `authentication` service `Running`.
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use chrono::Utc;
use tokio::sync::Mutex;
use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use ring::{aead, rand::SecureRandom};

use crate::{
	AirError,
	ApplicationState::ApplicationState::Struct,
	Authentication::{
		AuthSession,
		CredentialsStore::Struct as CredentialsStore,
		CryptoKeys::Struct as CryptoKeys,
	},
	Configuration::ConfigurationManager,
	Result,
	Utility,
	dev_log,
};

/// Authentication service implementation
pub struct AuthenticationService {
	/// Application state
	pub AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

	/// Active sessions
	pub Sessions:Arc<BBTreeMap<String, AuthSession::Struct>>,

	/// Credentials storage
	pub Credentials:Arc<Mutex<CredentialsStore>>,

	/// Cryptographic keys
	pub CryptoKeys:Arc<Mutex<CryptoKeys>>,

	/// AEAD algorithm for encryption/decryption
	pub AeadAlgo:&'static aead::Algorithm,

	/// Abort handle of the background task spawned by `StartBackgroundTasks`
	pub BackgroundTask:Arc<Mutex<Option<tokio::task::AbortHandle>>>,
}

impl AuthenticationService {
	/// Create a new authentication service.
	///
	/// # Errors
	///
	/// Returns the error from credentials path expansion, or
	/// `AirError::Authentication` when the credentials file cannot be read or
	/// parsed, key generation fails, or the service status update fails.
	pub async fn New(
		AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,
	) -> Result<Self> {
		let AuthenticationConfig =
			AppState.GetConfiguration().await.Authentication.clone();

		// Expand credentials path
		let CredentialsPath = ConfigurationManager::Struct::ExpandPath(
			&AuthenticationConfig.CredentialsPath,
		)?;

		// Load or create credentials store
		let CredentialsStore =
			Self::LoadCredentialsStore(&CredentialsPath).await?;

		// Generate cryptographic keys
		let CryptoKeys = Self::GenerateCryptoKeys()?;

		let Service = Self {
			AeadAlgo:&aead::AES_256_GCM,

			AppState,

			Credentials:Arc::new(Mutex::new(CredentialsStore)),

			CryptoKeys:Arc::new(Mutex::new(CryptoKeys)),

			Sessions:Arc::new(BBTreeMap::new()),

			BackgroundTask:Arc::new(Mutex::new(None)),
		};

		// Initialize service status
		A!(Authentication(
			Service
				.AppState
				.UpdateServiceStatus(
					"authentication",
					crate::ApplicationState::ServiceStatus::Enum::Running,
				)
				.await
		))?;

		Ok(Service)
	}

	/// Authenticate a user and return a signed session token.
	///
	/// # Errors
	///
	/// Returns `AirError::Authentication` for empty input, missing or invalid
	/// credentials, a wrong password, or token generation failure.
	pub async fn AuthenticateUser(
		&self,

		Username:String,

		Password:String,

		Provider:String,
	) -> Result<String> {
		// Validate input
		if Username.is_empty() || Password.is_empty() || Provider.is_empty() {
			return Err(AirError::Authentication(
				"Invalid authentication parameters".to_string(),
			));
		}

		// Pick up a credentials-path change before reading the store.
		self.SyncCredentialsPath().await?;

		// Check credentials
		let _UserCredentials =
			self.ValidateCredentials(&Username, &Password, &Provider).await?;

		// Generate session token
		let Token = self.GenerateSessionToken(&Username, &Provider).await?;

		// Create session
		let SessionID = Utility::GenerateRequestID();

		let TokenExpirationHours = self
			.AppState
			.GetConfiguration()
			.await
			.Authentication
			.TokenExpirationHours;

		let Session = AuthSession::Struct {
			CreatedAt:chrono::Utc::now(),

			ExpiresAt:chrono::Utc::now()
				+ chrono::Duration::hours(TokenExpirationHours as i64),

			IsValid:true,

			Provider:Provider.clone(),

			SessionID,

			Token:Token.clone(),

			UserID:Username.clone(),
		};

		// Store session
		{
			let _ = self.Sessions.insert(Session.SessionID.clone(), Session);
		}

		// Update credentials usage
		self.UpdateCredentialsUsage(&Username, &Provider).await?;

		Ok(Token)
	}

	/// Reload the credentials store when the live
	/// `Authentication.CredentialsPath` differs from the loaded store's path.
	///
	/// # Errors
	///
	/// Returns the error from expanding the configured path or from reading
	/// and parsing the credentials file at the new path.
	async fn SyncCredentialsPath(&self) -> Result<()> {
		let AuthenticationConfig =
			self.AppState.GetConfiguration().await.Authentication.clone();

		let ConfiguredPath = ConfigurationManager::Struct::ExpandPath(
			&AuthenticationConfig.CredentialsPath,
		)?;

		let ConfiguredPathString = ConfiguredPath.display().to_string();

		let mut Store = self.Credentials.lock().await;

		if Store.FilePath != ConfiguredPathString {
			let NewStore = Self::LoadCredentialsStore(&ConfiguredPath).await?;

			*Store = NewStore;

			dev_log!(
				"lifecycle",
				"[Authentication] Credentials path updated to {}",
				ConfiguredPathString
			);
		}

		Ok(())
	}

	/// Validate user credentials
	async fn ValidateCredentials(
		&self,

		Username:&str,

		Password:&str,

		Provider:&str,
	) -> Result<crate::Authentication::AuthSession::Credentials::Struct> {
		let CredentialsStore = self.Credentials.lock().await;

		let Key = format!("{}:{}", Provider, Username);

		match CredentialsStore.Credentials.get(&Key) {
			Some(Credentials) => {
				let Invalid = AirError::Authentication(
					"Credentials are invalid".to_string(),
				);

				A!(Guard(Credentials.IsValid, Invalid));

				// Decrypt the stored password and compare it in plaintext.
				let DecryptedPassword = self
					.DecryptPassword(&Credentials.EncryptedPassword)
					.await?;

				if DecryptedPassword == Password {
					Ok(Credentials.clone())
				} else {
					Err(AirError::Authentication(
						"Invalid password".to_string(),
					))
				}
			},

			None => Err(AirError::Authentication("User not found".to_string())),
		}
	}

	/// Generate a session token
	async fn GenerateSessionToken(
		&self,

		Username:&str,

		Provider:&str,
	) -> Result<String> {
		let CryptoKeys = self.CryptoKeys.lock().await;

		let Payload = format!(
			"{}:{}:{}",
			Username,
			Provider,
			Utility::CurrentTimestamp()
		);

		// Sign the payload
		let Signature = CryptoKeys.SigningKey.sign(Payload.as_bytes());

		// Encode token
		let Token = URL_SAFE.encode(format!(
			"{}:{}",
			Payload,
			URL_SAFE.encode(Signature.as_ref())
		));

		Ok(Token)
	}

	/// Update credentials usage timestamp
	async fn UpdateCredentialsUsage(
		&self,

		Username:&str,

		Provider:&str,
	) -> Result<()> {
		let mut CredentialsStore = self.Credentials.lock().await;

		match CredentialsStore
			.Credentials
			.get_mut(&format!("{}:{}", Provider, Username))
		{
			Some(Credentials) => {
				Credentials.LastUsed = Utc::now();
			},

			None => {},
		}

		// Save updated credentials
		self.SaveCredentialsStore(&CredentialsStore).await?;

		Ok(())
	}

	/// Encrypt password
	async fn EncryptPassword(&self, Password:&str) -> Result<String> {
		let CryptoKeys = self.CryptoKeys.lock().await;

		// Use AES-256-GCM via ring::aead. Prefix nonce to ciphertext and base64
		// encode.
		let UnboundKey = aead::UnboundKey::new(
			&aead::AES_256_GCM,
			&CryptoKeys.EncryptionKey,
		)
		.map_err(|e| {
			AirError::Authentication(format!(
				"Failed to create AEAD key: {:?}",
				e
			))
		})?;

		let LessSafe = aead::LessSafeKey::new(UnboundKey);

		let mut NonceBytes = [0u8; 12];

		ring::rand::SystemRandom::new().fill(&mut NonceBytes).map_err(|e| {
			AirError::Authentication(format!(
				"Failed to generate nonce: {:?}",
				e
			))
		})?;

		let Nonce = aead::Nonce::assume_unique_for_key(NonceBytes);

		let mut InOut = Password.as_bytes().to_vec();

		// Reserve space for tag
		InOut.extend_from_slice(&[0u8; 16]); // AES_256_GCM tag length is 16 bytes

		LessSafe
			.seal_in_place_append_tag(Nonce, aead::Aad::empty(), &mut InOut)
			.map_err(|e| {
				AirError::Authentication(format!("Encryption failed: {:?}", e))
			})?;

		// Store nonce + ciphertext
		let mut Out = Vec::with_capacity(NonceBytes.len() + InOut.len());

		Out.extend_from_slice(&NonceBytes);

		Out.extend_from_slice(&InOut);

		Ok(URL_SAFE.encode(&Out))
	}

	/// Decrypt password
	async fn DecryptPassword(&self, EncryptedPassword:&str) -> Result<String> {
		let CryptoKeys = self.CryptoKeys.lock().await;

		let Data = URL_SAFE.decode(EncryptedPassword).map_err(|e| {
			AirError::Authentication(format!(
				"Failed to decode password: {}",
				e
			))
		})?;

		if Data.len() < 12 + aead::AES_256_GCM.tag_len() {
			return Err(AirError::Authentication(
				"Encrypted data too short".to_string(),
			));
		}

		let (NonceBytes, CipherBytes) = Data.split_at(12);

		let mut NonceArr = [0u8; 12];

		NonceArr.copy_from_slice(&NonceBytes[0..12]);

		let mut CipherVec = CipherBytes.to_vec();

		String::from_utf8(
			aead::LessSafeKey::new(
				aead::UnboundKey::new(
					&aead::AES_256_GCM,
					&CryptoKeys.EncryptionKey,
				)
				.map_err(|e| {
					AirError::Authentication(format!(
						"Failed to create AEAD key: {:?}",
						e
					))
				})?,
			)
			.open_in_place(
				aead::Nonce::assume_unique_for_key(NonceArr),
				aead::Aad::empty(),
				&mut CipherVec,
			)
			.map_err(|e| {
				AirError::Authentication(format!("Decryption failed: {:?}", e))
			})?
			.to_vec(),
		)
		.map_err(|e| {
			AirError::Authentication(format!(
				"Failed to decode password string: {}",
				e
			))
		})
	}

	/// Load credentials store from file
	async fn LoadCredentialsStore(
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

	/// Generate cryptographic keys
	fn GenerateCryptoKeys() -> Result<CryptoKeys> {
		// Generate signing key
		let Rng = ring::rand::SystemRandom::new();

		let Pkcs8Bytes = ring::signature::Ed25519KeyPair::generate_pkcs8(&Rng)
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to generate signing key: {}",
					e
				))
			})?;

		let SigningKey =
			ring::signature::Ed25519KeyPair::from_pkcs8(Pkcs8Bytes.as_ref())
				.map_err(|e| {
					AirError::Authentication(format!(
						"Failed to load signing key: {}",
						e
					))
				})?;

		// Generate encryption key
		let mut EncryptionKey = [0u8; 32];

		ring::rand::SystemRandom::new()
			.fill(&mut EncryptionKey)
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to generate encryption key: {}",
					e
				))
			})
			.map_err(|e| {
				AirError::Authentication(format!(
					"Failed to generate encryption key: {}",
					e
				))
			})?;

		Ok(CryptoKeys { EncryptionKey, SigningKey })
	}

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

	/// Background task for session cleanup
	async fn BackgroundTask(&self) {
		let mut Interval =
			tokio::time::interval(tokio::time::Duration::from_secs(300)); // 5 minutes

		loop {
			Interval.tick().await;

			// Clean up expired sessions
			self.CleanupExpiredSessions().await;

			// Save credentials periodically
			match self.SaveCredentialsPeriodically().await {
				Err(E) => {
					dev_log!(
						"lifecycle",
						"error: [Authentication] Failed to save credentials: \
						 {}",
						E
					);
				},

				Ok(_) => {},
			}
		}
	}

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

	/// Save credentials periodically
	async fn SaveCredentialsPeriodically(&self) -> Result<()> {
		self.SyncCredentialsPath().await?;

		let CredentialsStore = self.Credentials.lock().await;

		self.SaveCredentialsStore(&CredentialsStore).await
	}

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

impl Clone for AuthenticationService {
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

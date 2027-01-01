//! # Authentication::AuthSession: one authenticated session
//!
//! ## Contract
//!
//! - `Struct { SessionID, UserID, Provider, Token, CreatedAt, ExpiresAt,
//!   IsValid }`: a session's identity, provider, token and validity window.
//! - `Credentials::AuthSessionCredentials { UserID, Provider,
//!   EncryptedPassword, LastUsed, IsValid }`: the stored credential record for
//!   one user.
//! - `MUST NOT` treat `IsValid` as clock-derived: it is a stored flag
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate expiry or token signatures: `IsValid` and `ExpiresAt`
//!   are data; `AuthenticationService` owns cleanup and checks.
//! - The inline `Credentials` module makes this file hold two definitions.
//! - Serde keys `SessionID` and `UserID` use canonical acronym casing.

/// Stored user credential records.
pub mod Credentials {
	//! # Authentication::AuthSession::Credentials: stored user credentials
	//!
	//! ## Contract
	//!
	//! - `Struct { UserID, Provider, EncryptedPassword, LastUsed, IsValid }`:
	//!   one user's provider, encrypted password, last-use time and validity.
	//! - `MUST` store ciphertext in `EncryptedPassword`; `MUST NOT` treat the
	//!   field as a plaintext secret.
	//!
	//! ## Limits
	//!
	//! - Does not encrypt, decrypt or verify anything: the field type is
	//!   `String`, so encryption is enforced only by the writer.
	//! - Serde key `UserID` uses canonical acronym casing.

	/// A user's stored credential record.
	#[derive(Debug, Clone, Serialize, Deserialize)]
	pub struct AuthSessionCredentials {
		/// Identifier of the user.
		#[serde(rename = "UserID")]
		pub UserID: String,

		/// Authentication provider name.
		pub Provider: String,

		/// Ciphertext of the user's password.
		pub EncryptedPassword: String,

		/// Timestamp of the last successful use.
		pub LastUsed: DateTime<Utc>,

		/// Whether the credential may still be used.
		pub IsValid: bool,
	}

	use chrono::{DateTime, Utc};
	use serde::{Deserialize, Serialize};
}

/// An authenticated session record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthenticationAuthSession {
	/// Identifier of the session.
	#[serde(rename = "SessionID")]
	pub SessionID: String,

	/// Identifier of the owning user.
	#[serde(rename = "UserID")]
	pub UserID: String,

	/// Authentication provider name.
	pub Provider: String,

	/// Session token issued to the client.
	pub Token: String,

	/// Timestamp when the session was created.
	pub CreatedAt: DateTime<Utc>,

	/// Timestamp when the session stops being valid.
	pub ExpiresAt: DateTime<Utc>,

	/// Stored validity flag.
	pub IsValid: bool,
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

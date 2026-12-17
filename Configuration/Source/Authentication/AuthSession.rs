//! # Authentication::AuthSession: one authenticated session
//!
//! ## What this is
//!
//! A session's identifier, user, provider, token and validity window.
//!
//! ## What it refuses
//!
//! - An unbounded session: `ExpiresAt` is part of the record, so a session
//!   always carries the moment it stops being valid.
//! - A guessed validity: `IsValid` is stored, not inferred from the clock here.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub mod Credentials {

	//! # AuthSession::Credentials: stored user credentials
	//!
	//! ## What this is
	//!
	//! A user's provider, encrypted password, last use and validity.
	//!
	//! ## What it refuses
	//!
	//! - A plaintext password: the field is `EncryptedPassword`, so nothing
	//!   here can carry a readable secret.
	//! - A silent staleness: `LastUsed` and `IsValid` travel with the
	//!   credential, so a reader can tell whether it is still usable.

	use chrono::{DateTime, Utc};
	use serde::{Deserialize, Serialize};

	#[derive(Debug, Clone, Serialize, Deserialize)]
	pub struct Struct {
		#[serde(rename = "UserId")]
		pub UserID:String,

		pub Provider:String,

		pub EncryptedPassword:String,

		pub LastUsed:DateTime<Utc>,

		pub IsValid:bool,
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	#[serde(rename = "SessionId")]
	pub SessionID:String,

	#[serde(rename = "UserId")]
	pub UserID:String,

	pub Provider:String,

	pub Token:String,

	pub CreatedAt:DateTime<Utc>,

	pub ExpiresAt:DateTime<Utc>,

	pub IsValid:bool,
}

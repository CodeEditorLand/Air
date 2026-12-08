//! # AuthSession::Credentials: stored user credentials
//!
//! ## What this is
//!
//! A user's provider, encrypted password, last use and validity.
//!
//! ## What it refuses
//!
//! - A plaintext password: the field is `EncryptedPassword`, so nothing here can
//!   carry a readable secret.
//! - A silent staleness: `LastUsed` and `IsValid` travel with the credential, so a
//!   reader can tell whether it is still usable.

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

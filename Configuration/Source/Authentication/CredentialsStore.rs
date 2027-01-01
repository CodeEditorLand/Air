//! # Authentication::CredentialsStore: the stored credentials
//!
//! ## Contract
//!
//! - `Struct { Credentials, FilePath }`: a map of credentials keyed by owner
//!   string and the file path used for persistence.
//! - `MUST` key every credential by an owner string (mechanism: `BBTreeMap` key
//!   type).
//!
//! ## Limits
//!
//! - Does not read, write or lock `FilePath`; persistence is performed by
//!   `AuthenticationService`.
//! - Does not reject an empty owner key or validate the stored records.

/// Credentials storage.
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthenticationCredentialsStore {
	/// Stored credentials keyed by owner identifier.
	pub Credentials:
		BBTreeMap<String, AuthSession::Credentials::AuthSessionCredentials>,

	/// Path the credentials store is persisted to.
	pub FilePath: String,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Authentication::{AuthSession, AuthSession::Credentials};

//! # Authentication::CredentialsStore: the stored credentials
//!
//! ## Contract
//!
//! - `Struct { Credentials, FilePath }`: a map of credentials keyed by owner
//!   string and the file path used for persistence.
//! - `MUST` key every credential by an owner string (mechanism: `HashMap` key
//!   type).
//!
//! ## Limits
//!
//! - Does not read, write or lock `FilePath`; persistence is performed by
//!   `AuthenticationService`.
//! - Does not reject an empty owner key or validate the stored records.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Authentication::AuthSession;
use crate::Authentication::AuthSession::Credentials;

/// Credentials storage.
#[derive(Debug, Serialize, Deserialize)]
pub struct Struct {
	/// Stored credentials keyed by owner identifier.
	pub Credentials:HashMap<String, AuthSession::Credentials::Struct>,

	/// Path the credentials store is persisted to.
	pub FilePath:String,
}

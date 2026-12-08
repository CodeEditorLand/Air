//! # Authentication::CredentialsStore: the stored credentials
//!
//! ## What this is
//!
//! A map of credentials keyed by owner, together with the file path the store
//! is persisted to.
//!
//! ## What it refuses
//!
//! - An unowned credential: every entry is keyed by a string, so a credential
//!   cannot be stored without naming who it belongs to.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Authentication::AuthSession::{self, Credentials};

/// Credentials storage
#[derive(Debug, Serialize, Deserialize)]
pub struct CredentialsStore {
	pub Credentials:HashMap<String, AuthSession::Credentials::Struct>,

	pub FilePath:String,
}

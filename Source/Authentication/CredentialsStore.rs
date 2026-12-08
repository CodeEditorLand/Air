use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Authentication::AuthSession::{self, Credentials};

/// Credentials storage
#[derive(Debug, Serialize, Deserialize)]
pub struct CredentialsStore {
	pub Credentials:HashMap<String, AuthSession::Credentials::Struct>,

	pub FilePath:String,
}

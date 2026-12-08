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

pub mod Credentials;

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

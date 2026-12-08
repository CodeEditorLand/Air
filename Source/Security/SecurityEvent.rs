//! # Security::SecurityEvent: one audit entry
//!
//! ## What this is
//!
//! When a security event happened, what kind it was, how severe, and the
//! context that explains it.
//!
//! ## What it refuses
//!
//! - An undated entry: `Timestamp` is required, so the audit history cannot
//!   contain an event that cannot be placed in time.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{
	SecurityEventType::Enum as SecurityEventType,
	SecuritySeverity::Enum as SecuritySeverity,
};

/// Security event audit log
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Event timestamp
	pub Timestamp:u64,

	/// Event type
	pub EventType:SecurityEventType,

	/// Event severity
	pub Severity:SecuritySeverity,

	/// Source IP address (if applicable)
	pub SourceIp:Option<String>,

	/// Client ID (if applicable)
	#[serde(rename = "ClientId")]
	pub ClientID:Option<String>,

	/// Event details
	pub Details:String,

	/// Additional metadata
	pub Metadata:HashMap<String, String>,
}

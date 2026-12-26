//! # LibraryAir::Security::SecurityEvent: one audit entry
//!
//! ## Contract
//!
//! - `Struct { Timestamp, EventType, Severity, SourceIP, ClientID, Details,
//!   Metadata }`: serializable audit entry with field names as serde keys;
//!   `ClientID` serializes as `ClientId`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `SecurityAuditor::LogEvent`
//!   records it.
//! - `Timestamp` is a plain `u64` and is not validated; a caller can pass any
//!   value, including zero.

/// Security event audit log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Event timestamp.
	pub Timestamp:u64,

	/// Event type.
	pub EventType:SecurityEventType,

	/// Event severity.
	pub Severity:SecuritySeverity,

	/// Source IP address (if applicable).
	#[serde(rename = "SourceIp")]
	pub SourceIP:Option<String>,

	/// Client ID (if applicable); serde key `ClientId`.
	#[serde(rename = "ClientId")]
	pub ClientID:Option<String>,

	/// Event details.
	pub Details:String,

	/// Additional metadata.
	pub Metadata:HashMap<String, String>,
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Security::{
	SecurityEventType::Enum as SecurityEventType,
	SecuritySeverity::Enum as SecuritySeverity,
};

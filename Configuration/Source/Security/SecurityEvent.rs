//! # LibraryAir::Security::SecurityEvent: one audit entry
//!
//! ## Contract
//!
//! - `Struct { Timestamp, EventType, Severity, SourceIP, ClientID, Details,
//!   Metadata }`: serializable audit entry with canonical field names as serde
//!   keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `SecurityAuditor::LogEvent`
//!   records it.
//! - `Timestamp` is a plain `u64` and is not validated; a caller can pass any
//!   value, including zero.

/// Security event audit log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySecurityEvent {
	/// Event timestamp.
	pub Timestamp: u64,

	/// Event type.
	pub EventType: SecurityEventType,

	/// Event severity.
	pub Severity: SecuritySeverity,

	/// Source IP address (if applicable).
	#[serde(rename = "SourceIP")]
	pub SourceIP: Option<String>,

	/// Client ID (if applicable); serde key `ClientID`.
	#[serde(rename = "ClientID")]
	pub ClientID: Option<String>,

	/// Event details.
	pub Details: String,

	/// Additional metadata.
	pub Metadata: BBTreeMap<String, String>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Security::{
	SecurityEventType::SecuritySecurityEventType as SecurityEventType,
	SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
};

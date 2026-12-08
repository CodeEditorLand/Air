//! # Security::SecurityEventType: what kind of security event happened
//!
//! ## What this is
//!
//! The closed set of events the auditor records: authentication success and
//! failure, rate-limit violation, and their siblings.
//!
//! ## What it refuses
//!
//! - A free-form label: the set is closed, so a new kind of event is a variant
//!   rather than a string every reader has to parse.

use serde::{Deserialize, Serialize};

/// Security event types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecurityEventType {
	/// Authentication attempt succeeded
	AuthSuccess,

	/// Authentication attempt failed
	AuthFailure,

	/// Rate limit violation
	RateLimitViolation,

	/// Key rotation performed
	KeyRotation,

	/// Configuration changed
	ConfigChange,

	/// Access denied
	AccessDenied,

	/// Encryption key generated
	KeyGenerated,

	/// Decryption failure
	DecryptionFailure,

	/// File integrity check failed
	IntegrityCheckFailed,

	/// Security policy violation
	PolicyViolation,
}

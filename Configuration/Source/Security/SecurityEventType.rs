//! # LibraryAir::Security::SecurityEventType: what kind of security event happened
//!
//! ## Contract
//!
//! - `Enum { AuthSuccess, AuthFailure, RateLimitViolation, KeyRotation,
//!   ConfigChange, AccessDenied, KeyGenerated, DecryptionFailure,
//!   IntegrityCheckFailed, PolicyViolation }`: closed set of audited event
//!   kinds, serialized with the variant names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; there is no string mapping beyond
//!   serde's variant names.

/// Security event types.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecuritySecurityEventType {

	/// Authentication attempt succeeded.
	AuthSuccess,

	/// Authentication attempt failed.
	AuthFailure,

	/// Rate limit violation.
	RateLimitViolation,

	/// Key rotation performed.
	KeyRotation,

	/// Configuration changed.
	ConfigChange,

	/// Access denied.
	AccessDenied,

	/// Encryption key generated.
	KeyGenerated,

	/// Decryption failure.
	DecryptionFailure,

	/// File integrity check failed.
	IntegrityCheckFailed,

	/// Security policy violation.
	PolicyViolation,
}

use serde::{Deserialize, Serialize};

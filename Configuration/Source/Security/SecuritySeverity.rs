//! # LibraryAir::Security::SecuritySeverity: how serious a security event is
//!
//! ## Contract
//!
//! - `Enum { Informational, Warning, Error, Critical }`: severity of a recorded
//!   event, serialized with the variant names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; no ordering or `Display` impl.

/// Security severity levels.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecuritySecuritySeverity {

	/// Routine information.
	Informational,

	/// Warning that may need attention.
	Warning,

	/// Error condition.
	Error,

	/// Critical security event.
	Critical,
}

use serde::{Deserialize, Serialize};

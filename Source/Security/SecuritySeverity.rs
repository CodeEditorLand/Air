//! # Security::SecuritySeverity: how serious a security event is
//!
//! ## What this is
//!
//! Four levels - informational, warning, error, critical - for a recorded
//! security event.
//!
//! ## What it refuses
//!
//! - A single "security event" bucket: informational and critical stay
//!   distinguishable, so an audit trail can be triaged rather than read end to
//!   end.

use serde::{Deserialize, Serialize};

/// Security severity levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecuritySeverity {
	Informational,

	Warning,

	Error,

	Critical,
}

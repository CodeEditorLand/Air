//! # crate::CLI::ResponseTypes::ServiceHealth: Coarse service health classification.
//!
//! ## What this is
//!
//! Coarse service health classification.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

/// Coarse service health classification.
#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
pub enum ServiceHealth {
	Healthy,

	Degraded,

	Unhealthy,

	Unknown,
}

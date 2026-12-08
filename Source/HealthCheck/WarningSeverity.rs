//! # HealthCheck::WarningSeverity: how serious a warning is
//!
//! ## What this is
//!
//! Low, medium, high and critical, for a single health warning.
//!
//! ## What it refuses
//!
//! - A single "warning" bucket: low and critical stay distinguishable, so no
//!   caller can treat them alike by accident.

use serde::{Deserialize, Serialize};

/// Warning severity levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WarningSeverity {
	Low,

	Medium,

	High,

	Critical,
}

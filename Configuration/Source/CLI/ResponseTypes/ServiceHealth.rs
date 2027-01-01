//! # LibraryAir::CLI::ResponseTypes::ServiceHealth: service health classification
//!
//! ## Contract
//!
//! - `ResponseTypesServiceHealth`: coarse health classification with `Healthy`, `Degraded`,
//!   `Unhealthy` and `Unknown`; `Clone` and `Copy`.
//! - `MUST` serialize variants as `HEALTHY`, `DEGRADED`, `UNHEALTHY` and
//!   `UNKNOWN` (mechanism: `#[serde(rename_all = "UPPERCASE")]`).
//!
//! ## Limits
//!
//! - Nothing at this level: data enum; the daemon owns probing and choosing the
//!   classification.

/// Coarse service health classification.
#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
pub enum ResponseTypesServiceHealth {

	/// Service is healthy.
	Healthy,

	/// Service is degraded but responding.
	Degraded,

	/// Service is unhealthy.
	Unhealthy,

	/// Service health is unknown.
	Unknown,
}

use serde::{Deserialize, Serialize};

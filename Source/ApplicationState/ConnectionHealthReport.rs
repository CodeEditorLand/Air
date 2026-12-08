//! # ApplicationState::ConnectionHealthReport: a health snapshot
//!
//! ## What this is
//!
//! How many connections exist, how many are healthy and how many are stale,
//! broken down by connection type, with the moment the snapshot was taken.
//!
//! ## What it refuses
//!
//! - A health claim without a sample time: `LastChecked` travels with the
//!   counts, so a stale report cannot be read as a live one.
//! - A total that disagrees with its parts: healthy plus stale are reported
//!   beside the total they came from.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Connection health report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionHealthReport {
	pub TotalConnection:usize,

	pub HealthyConnection:usize,

	pub StaleConnection:usize,

	pub ConnectionByType:HashMap<String, usize>,

	pub LastChecked:u64,
}

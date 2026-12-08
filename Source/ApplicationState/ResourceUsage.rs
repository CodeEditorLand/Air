//! # ApplicationState::ResourceUsage: the daemon's own footprint
//!
//! ## What this is
//!
//! Memory, CPU, disk and network figures for the process, with the timestamp of
//! the sample that produced them.
//!
//! ## What it refuses
//!
//! - A figure without an age: `LastUpdated` travels with the numbers, so a
//!   reader can tell how stale a sample is before acting on it.

use serde::{Deserialize, Serialize};

/// Resource usage tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
	pub MemoryUsageMb:f64,

	pub CPUUsagePercent:f64,

	pub DiskUsageMb:f64,

	pub NetworkUsageMbps:f64,

	pub LastUpdated:u64,
}

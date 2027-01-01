//! # ApplicationState::ResourceUsage: the daemon's own footprint
//!
//! ## Contract
//!
//! - `Struct { MemoryUsageMb, CPUUsagePercent, DiskUsageMb, NetworkUsageMbps,
//!   LastUpdated }`: memory, CPU, disk and network figures with the sample
//!   timestamp.
//! - `MUST NOT` read a figure without its age: `LastUpdated` travels in the
//!   same struct (mechanism: type).
//!
//! ## Limits
//! - Classification: external wire/API snapshot payload (serde
//!   Serialize/Deserialize, projected into gRPC resource responses and CLI
//!   output) - boundary payload preserved verbatim, not a Container row;
//!   measurement rows live in HealthCheck::Record.
//!
//! - Holds no sampling or validation logic: the writer supplies every value and
//!   nothing here checks units or freshness.

/// A resource-usage sample for the daemon process.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationStateResourceUsage {
	/// Memory usage in megabytes.
	pub MemoryUsageMb: f64,

	/// CPU usage as a percentage.
	pub CPUUsagePercent: f64,

	/// Disk usage in megabytes.
	pub DiskUsageMb: f64,

	/// Network usage in megabits per second.
	pub NetworkUsageMbps: f64,

	/// Unix timestamp of the last update.
	pub LastUpdated: u64,
}

use serde::{Deserialize, Serialize};

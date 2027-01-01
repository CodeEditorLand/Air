//! # ApplicationState::ConnectionHealthReport: a health snapshot
//!
//! ## Contract
//!
//! - `Struct { TotalConnection, HealthyConnection, StaleConnection,
//!   ConnectionByType, LastChecked }`: connection counts by type with the
//!   sample timestamp.
//! - `MUST NOT` read a report without its sample time: `LastChecked` travels in
//!   the same struct (mechanism: type).
//!
//! ## Limits
//! - Classification: external wire/API health snapshot payload (serde
//!   Serialize/Deserialize) - boundary payload preserved verbatim, not a
//!   Container row.
//!
//! - Carries no consistency check: healthy plus stale is not verified against
//!   `TotalConnection`, and `LastChecked` is not checked for freshness.

/// A point-in-time snapshot of connection health.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationStateConnectionHealthReport {
	/// Number of tracked connections.
	pub TotalConnection: usize,

	/// Number of active connections with a recent heartbeat.
	pub HealthyConnection: usize,

	/// Number of connections whose heartbeat is older than the stale cutoff.
	pub StaleConnection: usize,

	/// Connection count keyed by the debug spelling of `ConnectionType`.
	pub ConnectionByType: BBTreeMap<String, usize>,

	/// Unix timestamp of the snapshot.
	pub LastChecked: u64,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

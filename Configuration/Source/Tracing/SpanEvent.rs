//! # Tracing::SpanEvent: one moment inside a span
//!
//! ## Contract
//!
//! - `TracingSpanEvent`: serializable event carrying `timestamp`, `name` and
//!   `attributes`.
//! - `MUST` carry a `timestamp` value, so every event has a place in its span
//!   (mechanism: non-optional `u64` field).
//!
//! ## Limits
//!
//! - Does not enforce timestamp ordering, uniqueness or unit; the caller
//!   supplies the value.
//! - Does not validate attribute keys or redact sensitive values here.

/// Event within a span.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingSpanEvent {
	/// Milliseconds since the UNIX epoch when the event was recorded.
	pub timestamp: u64,

	/// Event name.
	pub name: String,

	/// Key-value attributes describing the event.
	pub attributes: BBTreeMap<String, String>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

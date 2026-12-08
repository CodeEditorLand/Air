//! # Tracing::SpanEvent: one moment inside a span
//!
//! ## What this is
//!
//! When something happened within a span, what it was called, and the
//! attributes that describe it.
//!
//! ## What it refuses
//!
//! - An undated event: `timestamp` is required, so an event cannot be recorded
//!   out of order or without a place in the span.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Event within a span
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanEvent {
	pub timestamp:u64,

	pub name:String,

	pub attributes:HashMap<String, String>,
}

//! # Tracing::SpanStatus: where a span stands
//!
//! ## What this is
//!
//! The five states a span moves through: started, active, completed, failed and
//! cancelled.
//!
//! ## What it refuses
//!
//! - A bare "done": completed, failed and cancelled stay distinct, so a failed
//!   span is never counted as a finished one.

use serde::{Deserialize, Serialize};

/// Span status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SpanStatus {
	Started,

	Active,

	Completed,

	Failed,

	Cancelled,
}

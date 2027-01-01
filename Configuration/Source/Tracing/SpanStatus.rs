//! # Tracing::SpanStatus: where a span stands
//!
//! ## Contract
//!
//! - `TracingSpanStatus`: serializable span state with variants `Started`, `Active`,
//!   `Completed`, `Failed` and `Cancelled`.
//! - `MUST` keep `Completed`, `Failed` and `Cancelled` distinct variants, so a
//!   failed or cancelled span is never counted as a finished one (mechanism:
//!   distinct enum variants).
//!
//! ## Limits
//!
//! - Does not enforce legal state transitions; any variant can be assigned to a
//!   span at any time.
//! - `PartialEq` compares variants only; there is no ordering.

/// Span status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TracingSpanStatus {

	/// Span was created but has not started running.
	Started,

	/// Span is currently running.
	Active,

	/// Span finished without error.
	Completed,

	/// Span finished with an error.
	Failed,

	/// Span was cancelled before completion.
	Cancelled,
}

use serde::{Deserialize, Serialize};

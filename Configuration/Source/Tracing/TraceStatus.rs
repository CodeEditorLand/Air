//! # Tracing::TraceStatus: where a trace stands
//!
//! ## Contract
//!
//! - `TracingTraceStatus`: serializable trace state with variants `InProgress`, `Completed`,
//!   `Failed` and `Cancelled`.
//! - `MUST` keep `Failed` distinct from `Completed`, so a trace that broke is
//!   not reported as one that finished (mechanism: distinct enum variants).
//!
//! ## Limits
//!
//! - Does not enforce legal state transitions;
//!   `TraceGenerator::GetTraceMetadata` derives the status from span states.
//! - `PartialEq` compares variants only; there is no ordering.

/// Trace status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TracingTraceStatus {

	/// At least one span is still running or uncompleted.
	InProgress,

	/// Every span completed without error.
	Completed,

	/// At least one span failed.
	Failed,

	/// The trace was cancelled.
	Cancelled,
}

use serde::{Deserialize, Serialize};

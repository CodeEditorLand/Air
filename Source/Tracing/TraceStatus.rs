//! # Tracing::TraceStatus: where a trace stands
//!
//! ## What this is
//!
//! The four states a whole trace can be in: in progress, completed, failed and
//! cancelled.
//!
//! ## What it refuses
//!
//! - A flattened outcome: a failed trace is distinguishable from a completed
//!   one, so a trace that broke is not reported as a trace that finished.

use serde::{Deserialize, Serialize};

/// Trace status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TraceStatus {
	InProgress,

	Completed,

	Failed,

	Cancelled,
}

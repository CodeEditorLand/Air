//! # LibraryAir::Tracing::Events: span events, status and statistics
//!
//! Router for the event children; each child owns its contract.

#[path = "SpanEvent.rs"]
pub mod SpanEvent;

#[path = "SpanStatus.rs"]
pub mod SpanStatus;

#[path = "TraceStatistics.rs"]
pub mod TraceStatistics;

#[path = "TraceStatus.rs"]
pub mod TraceStatus;

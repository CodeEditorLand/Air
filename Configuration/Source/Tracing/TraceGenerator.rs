//! # Tracing::TraceGenerator: the span store and the sampling decision
//!
//! ## Contract
//!
//! - `TracingTraceGenerator`: the in-memory span store and sampling configuration; its methods
//!   live under `Methods` (`Construction`, `Identity`, `Span`, `Query`,
//!   `Sampling`, `Sanitize`) and `ImplDefault`.
//! - `new() -> Self` / `Default`: creates an empty span store with default
//!   sampling.
//! - `WithSampling(SamplingConfig) -> Result<Self>`: validates the config
//!   before installing it; an invalid config returns `Err(AirError::Internal)`.
//! - `GenerateTraceID() -> String` / `GenerateSpanID() -> String`: mint a UUID
//!   v4 string, falling back to a random `u64` hex string if generation panics.
//! - `ShouldSample(is_critical) -> bool`: compares a random `f64` against
//!   `critical_sample_rate` or `sample_rate`.
//! - `ParseTraceContext(header) -> Result<PropagationContext>`: extracts the
//!   `traceparent` trace id and parent span id after validating the W3C `00-<32
//!   hex>-<16 hex>-<2 hex>` shape; returns `Err(AirError::Internal)` when no
//!   valid `traceparent` is found.
//! - `CreateSpan(trace_id, operation_name, parent_span_id, attributes) ->
//!   Result<TraceSpan>`: inserts a new span in `Started` state; returns `Err`
//!   when the trace already holds `max_spans_per_trace` spans.
//! - `AddSpanEvent`, `MarkSpanActive`, `CompleteSpan`, `AddSpanAttribute`,
//!   `AddSpanAttributes`, `GetSpan` return `Err(AirError::Internal)` when the
//!   span id is unknown.
//! - `GetTraceSpans(trace_id) -> Result<Vec<TraceSpan>>`: returns every span
//!   for the trace, or an empty list; never errors.
//! - `GetTraceMetadata(trace_id) -> Result<TraceMetadata>`: derives status,
//!   root operation, duration and span count; errors when the trace has no
//!   spans or no root span.
//! - `ExportTrace(trace_id) -> Result<String>`: pretty-prints metadata and
//!   spans as JSON.
//! - `CleanupOldSpans(older_than_ms) -> Result<usize>`: removes completed spans
//!   older than the given TTL (defaulting to `trace_ttl_ms`) and returns the
//!   count removed.
//! - `GetStatistics() -> TraceStatistics`: tallies spans by status across all
//!   traces.
//! - `MUST` store spans in memory only and key them by span id.
//!
//! ## Limits
//!
//! - Nothing is persisted, exported off-process or cleaned up automatically.
//! - `ParseTraceContext` validates the W3C `traceparent` version, id lengths
//!   and lowercase hex, and rejects an all-zero trace or parent id; it ignores
//!   the trace-flags value and every other header field.
//! - `GetTraceMetadata` picks the first span with `parent_span_id == None` as
//!   root and reports `total_duration_ms` as the maximum single-span duration,
//!   not the sum.
//! - `SanitizeAttributes` and `SanitizeErrorMessage` redact only the listed key
//!   substrings and regex patterns.
//! - `CleanupOldSpans` only removes spans that have an `end_time`.
//!
//! Schema index: this file holds the `TracingTraceGenerator` declaration and declares its
//! method and sibling modules.

/// Trace ID generator and manager with sampling support
#[derive(Debug, Clone)]
pub struct TracingTraceGenerator {

	trace_spans:Arc<BBTreeMap<String, TraceSpan>>,

	sampling_config:Arc<RwLock<SamplingConfig>>,
}

#[path = "TraceGenerator/Methods.rs"]
pub mod Methods;

#[path = "TraceGenerator/Get.rs"]
pub mod Get;

#[path = "TraceGenerator/Initialize.rs"]
pub mod Initialize;

#[path = "TraceGenerator/Instance.rs"]
pub mod Instance;

#[path = "TraceGenerator/ImplDefault.rs"]
pub mod ImplDefault;

#[path = "TraceGenerator/InitializeDefault.rs"]
pub mod InitializeDefault;

use std::sync::Arc;

use bbtree::BBTreeMap;

use tokio::sync::RwLock;

use crate::Tracing::{
	SamplingConfig::SamplingConfiguration as SamplingConfig,
	TraceSpan::TracingTraceSpan as TraceSpan,
};

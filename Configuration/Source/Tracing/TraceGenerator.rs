//! # Tracing::TraceGenerator: the span store and the sampling decision
//!
//! ## Contract
//!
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	AirError,
	Result,
	Tracing::{
		PropagationContext::PropagationContext,
		SamplingConfig::SamplingConfig,
		SpanEvent::Struct as SpanEvent,
		SpanStatus::Enum as SpanStatus,
		TraceMetadata::Struct as TraceMetadata,
		TraceSpan::Struct as TraceSpan,
		TraceStatistics::Struct as TraceStatistics,
		TraceStatus::Enum as TraceStatus,
	},
	dev_log,
};

/// `true` when `Value` is `Length` lowercase hex digits and not all zero.
fn IsValidID(Value:&str, Length:usize) -> bool {

	Value.len() == Length
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))

		&& Value.bytes().any(|Each| Each != b'0')
}

/// `true` when `Value` is exactly `Length` lowercase hex digits.
fn IsHexID(Value:&str, Length:usize) -> bool {

	Value.len() == Length
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}

/// Trace ID generator and manager with sampling support
#[derive(Debug, Clone)]
pub struct TraceGenerator {

	trace_spans:Arc<BBTreeMap<String, TraceSpan>>,

	sampling_config:Arc<RwLock<SamplingConfig>>,
}

impl TraceGenerator {

	/// Create a new trace generator with default sampling.
	pub fn new() -> Self {
		Self {
			sampling_config:Arc::new(RwLock::new(SamplingConfig::default())),

			trace_spans:Arc::new(BBTreeMap::new()),
		}
	}

	/// Create a new trace generator with custom sampling.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<sampling_config>` fails
	/// `validate`.
	pub fn WithSampling(sampling_config:SamplingConfig) -> Result<Self> {
		sampling_config.validate().map_err(|e| {
			AirError::Internal(format!("Invalid sampling config: {}", e))
		})?;

		Ok(Self {
			sampling_config:Arc::new(RwLock::new(sampling_config)),
			trace_spans:Arc::new(BBTreeMap::new()),
		})
	}

	/// Generate a new trace ID with panic recovery
	pub fn GenerateTraceID() -> String {
		std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())
			.unwrap_or_else(|e| {
				dev_log!(
					"air",

					"error: [Tracing] Panic in GenerateTraceID, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			})
	}

	/// Generate a new span ID
	pub fn GenerateSpanID() -> String {
		std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())
			.unwrap_or_else(|e| {
				dev_log!(
					"air",

					"error: [Tracing] Panic in GenerateSpanID, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			})
	}

	/// Determine if a trace should be sampled based on configuration.
	pub async fn ShouldSample(&self, is_critical:bool) -> bool {
		let config = self.sampling_config.read().await;

		let rate = if is_critical {
			config.critical_sample_rate
		} else {
			config.sample_rate
		};

		rand::random::<f64>() < rate
	}

	/// Parse a W3C `traceparent` value from a trace context header.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the header contains no
	/// `traceparent` or its value is not a valid W3C `traceparent`
	/// (`00-<32 hex>-<16 hex>-<2 hex>`).
	pub fn ParseTraceContext(header:&str) -> Result<PropagationContext> {
		let parts:Vec<&str> = header.split(';').collect();

		let mut trace_id:Option<String> = None;

		let mut parent_span_id:Option<String> = None;

		for part in parts {
			let kv:Vec<&str> = part.split('=').collect();

			if kv.len() != 2 {
				continue;
			}

			match kv[0].trim() {
				"traceparent" => {
					let trace_parent:Vec<&str> =
						kv[1].trim().split('-').collect();

					if trace_parent.len() != 4
						|| trace_parent[0] != "00"
						|| !IsValidID(trace_parent[1], 32)

						|| !IsValidID(trace_parent[2], 16)

						|| !IsHexID(trace_parent[3], 2)

					{
						return Err(AirError::Internal(
							"Invalid trace context header".to_string(),
						));
					}

					trace_id = Some(trace_parent[1].to_string());

					parent_span_id = Some(trace_parent[2].to_string());
				},

				_ => {},
			}
		}

		let Some(trace_id) = trace_id else {
			return Err(AirError::Internal(
				"Invalid trace context header".to_string(),
			));
		};

		Ok(PropagationContext {
			CorrelationID:crate::Utility::GenerateRequestID(),
			ParentSpanID:parent_span_id,
			SpanID:Self::GenerateSpanID(),
			TraceID:trace_id,
		})
	}

	/// Create a new trace span in `Started` state.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the trace already holds
	/// `max_spans_per_trace` spans.
	pub async fn CreateSpan(
		&self,

		trace_id:String,

		operation_name:impl Into<String>,

		parent_span_id:Option<String>,

		attributes:Option<HashMap<String, String>>,
	) -> Result<TraceSpan> {
		let span_id = Self::GenerateSpanID();

		let operation_name = operation_name.into();

		let span = TraceSpan {
			attributes:A!(attributes |> Default),

			duration_ms:None,

			end_time:None,

			error:None,

			Events:Vec::new(),

			operation_name:operation_name.clone(),

			parent_span_id:parent_span_id.clone(),

			span_id:span_id.clone(),

			start_time:crate::Utility::CurrentTimestamp(),

			status:SpanStatus::Started,

			trace_id:trace_id.clone(),
		};

		let mut trace_span_count = 0usize;

		let _ = self.trace_spans.scan::<String, ()>(.., |_, s| {
			if s.trace_id == trace_id {
				trace_span_count += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		let config = self.sampling_config.read().await;

		if trace_span_count >= config.max_spans_per_trace {
			dev_log!(
				"air",

				"warn: [Tracing] Trace {} exceeds max spans ({}), dropping \
				 span {}",
				trace_id,

				config.max_spans_per_trace,

				span_id
			);

			return Err(AirError::Internal(
				"Max spans per trace exceeded".to_string(),
			));
		}

		drop(config);

		let _ = self.trace_spans.insert(span_id.clone(), span.clone());

		Ok(span)
	}

	/// Add an event to a span.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanEvent(
		&self,

		span_id:&str,

		event_name:impl Into<String>,

		attributes:HashMap<String, String>,
	) -> Result<()> {
		let event = SpanEvent {
			attributes:self.SanitizeAttributes(attributes),

			name:event_name.into(),

			timestamp:crate::Utility::CurrentTimestamp(),
		};

		match self.trace_spans.update(span_id, |_, span| {
			span.Events.push(event);
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Mark a span as active.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn MarkSpanActive(&self, span_id:&str) -> Result<()> {
		match self.trace_spans.update(span_id, |_, span| {
			span.status = SpanStatus::Active;
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Complete a span, recording `<error>` and marking it `Failed` when
	/// present, and return its duration in milliseconds.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn CompleteSpan(
		&self,

		span_id:&str,

		error:Option<String>,
	) -> Result<u64> {
		let Now = crate::Utility::CurrentTimestamp();

		let Updated = self.trace_spans.update(span_id, |_, span| {
			span.end_time = Some(Now);

			span.duration_ms = Some(Now.saturating_sub(span.start_time));

			span.status = if error.is_some() {
				SpanStatus::Failed
			} else {
				SpanStatus::Completed
			};

			span.error = error.map(|e| self.SanitizeErrorMessage(&e));

			span.duration_ms.unwrap_or(0)
		});

		match Updated {
			Some(Duration) => Ok(Duration),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Add one attribute to a span.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanAttribute(
		&self,

		span_id:&str,

		key:String,

		value:String,
	) -> Result<()> {
		self.AddSpanAttributes(span_id, HashMap::from([(key, value)])).await
	}

	/// Add multiple attributes to a span after sanitizing them.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanAttributes(
		&self,

		span_id:&str,

		attributes:HashMap<String, String>,
	) -> Result<()> {
		let sanitized = self.SanitizeAttributes(attributes);

		match self.trace_spans.update(span_id, |_, span| {
			for (key, value) in sanitized {
				span.attributes.insert(key, value);
			}
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Get a span by ID.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn GetSpan(&self, span_id:&str) -> Result<TraceSpan> {
		self.trace_spans.read(span_id, |_, span| span.clone()).ok_or_else(
			|| AirError::Internal(format!("Span not found: {}", span_id)),
		)
	}

	/// Get all spans for a trace, or an empty list when none exist.
	pub async fn GetTraceSpans(&self, trace_id:&str) -> Result<Vec<TraceSpan>> {
		let mut Spans = Vec::new();

		let _ = self.trace_spans.scan::<String, ()>(.., |_, span| {
			if span.trace_id == trace_id {
				Spans.push(span.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Ok(Spans)
	}

	/// Derive trace metadata from the spans recorded for `<trace_id>`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the trace has no spans or none of them
	/// has `parent_span_id == None`.
	pub async fn GetTraceMetadata(
		&self,

		trace_id:&str,
	) -> Result<TraceMetadata> {
		let trace_spans = self.GetTraceSpans(trace_id).await?;

		if trace_spans.is_empty() {
			return Err(AirError::Internal(format!(
				"Trace not found: {}",

				trace_id
			)));
		}

		let root_span = trace_spans
			.iter()
			.find(|s| s.parent_span_id.is_none())
			.ok_or_else(|| {
				AirError::Internal("No root span found".to_string())
			})?;

		let total_duration_ms =
			trace_spans.iter().filter_map(|s| s.duration_ms).max();

		let status =
			if trace_spans.iter().any(|s| s.status == SpanStatus::Failed) {
				TraceStatus::Failed
			} else if trace_spans.iter().all(|s| {
				s.status == SpanStatus::Completed
					|| s.status == SpanStatus::Failed
			}) {
				TraceStatus::Completed
			} else {
				TraceStatus::InProgress
			};

		let end_time = trace_spans.iter().filter_map(|s| s.end_time).max();

		Ok(TraceMetadata {
			end_time,
			root_operation:root_span.operation_name.clone(),
			root_span_id:root_span.span_id.clone(),
			start_time:root_span.start_time,
			status,
			total_duration_ms,
			total_spans:trace_spans.len(),
			trace_id:trace_id.to_string(),
		})
	}

	/// Export a trace as pretty-printed JSON with `metadata` and `spans`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the trace is missing and
	/// `AirError::Serialization` when JSON serialization fails.
	pub async fn ExportTrace(&self, trace_id:&str) -> Result<String> {
		let spans = self.GetTraceSpans(trace_id).await?;

		let metadata = self.GetTraceMetadata(trace_id).await?;

		let export = serde_json::json!({
			"metadata": metadata,
			"spans": spans,
		});

		serde_json::to_string_pretty(&export).map_err(|e| {
			AirError::Serialization(format!("Failed to export trace: {}", e))
		})
	}

	/// Remove completed spans whose end time is at least `<older_than_ms>`
	/// old, defaulting to `trace_ttl_ms`, and return the count removed.
	///
	/// # Panics
	///
	/// Panics when `older_than_ms` is `None` and the current runtime is
	/// single-threaded, because the TTL lookup uses
	/// `tokio::task::block_in_place`.
	pub async fn CleanupOldSpans(
		&self,

		older_than_ms:Option<u64>,
	) -> Result<usize> {
		let Now = crate::Utility::CurrentTimestamp();

		let ttl = older_than_ms.unwrap_or_else(|| {
			tokio::task::block_in_place(|| {
				tokio::runtime::Handle::current().block_on(async {
					self.sampling_config.read().await.trace_ttl_ms
				})
			})
		});

		let mut Stale = Vec::new();

		let _ = self.trace_spans.scan::<String, ()>(.., |Key, span| {
			if span.end_time.is_some_and(|end| Now.saturating_sub(end) >= ttl) {
				Stale.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Removed = 0usize;

		for Key in Stale {
			if self.trace_spans.remove(&Key).is_some() {
				Removed += 1;
			}
		}

		Ok(Removed)
	}

	/// Tally spans by status and count distinct trace ids across the store.
	pub async fn GetStatistics(&self) -> TraceStatistics {
		let mut trace_ids = std::collections::HashSet::new();

		let mut total_spans = 0u64;

		let mut completed_spans = 0u64;

		let mut failed_spans = 0u64;

		let mut in_progress_spans = 0u64;

		let _ = self.trace_spans.scan::<String, ()>(.., |_, s| {
			total_spans += 1;

			trace_ids.insert(s.trace_id.clone());

			match s.status {
				SpanStatus::Completed => completed_spans += 1,

				SpanStatus::Failed => failed_spans += 1,

				SpanStatus::Started | SpanStatus::Active => {
					in_progress_spans += 1
				},

				SpanStatus::Cancelled => {},
			}

			std::ops::ControlFlow::Continue(())
		});

		TraceStatistics {
			completed_spans,

			failed_spans,

			in_progress_spans,

			total_spans,

			total_traces:trace_ids.len() as u64,
		}
	}

	/// Replace attribute values whose keys contain a sensitive term with
	/// `[REDACTED]`.
	fn SanitizeAttributes(
		&self,

		mut attributes:HashMap<String, String>,
	) -> HashMap<String, String> {
		let sensitive_keys = vec![
			"password",

			"token",

			"secret",

			"api_key",

			"authorization",

			"credential",

			"auth",

			"private_key",

			"session_token",
		];

		// Collect keys first to avoid borrowing issues
		let attr_keys:Vec<String> = attributes.keys().cloned().collect();

		for key in sensitive_keys {
			let key_lower = key.to_lowercase();

			for attr_key in &attr_keys {
				if attr_key.to_lowercase().contains(&key_lower) {
					attributes
						.insert(attr_key.clone(), "[REDACTED]".to_string());
				}
			}
		}

		attributes
	}

	/// Replace credential-like substrings in `<message>` with redaction
	/// markers.
	fn SanitizeErrorMessage(&self, message:&str) -> String {
		let mut sanitized = message.to_string();

		let patterns:Vec<(&str, &str)> = vec![
			(r"(?i)password[=:]\S+", "password=[REDACTED]"),

			(r"(?i)token[=:]\S+", "token=[REDACTED]"),

			(r"(?i)secret[=:]\S+", "secret=[REDACTED]"),

			(r"(?i)(api|private)[_-]?key[=:]\S+", "api_key=[REDACTED]"),

			(
				r"(?i)authorization[=[:space:]]+Bearer[[:space:]]+\S+",

				"Authorization: Bearer ***",
			),
		];

		for (pattern, replacement) in patterns {
			match regex::Regex::new(pattern) {
				Ok(re) => {
					sanitized =
						re.replace_all(&sanitized, replacement).to_string();
				},

				Err(_) => {},
			}
		}

		sanitized
	}
}

impl Default for TraceGenerator {

	fn default() -> Self { Self::new() }
}

pub mod Get;

pub mod Initialize;

pub mod Instance;

/// Initialize tracing with the default configuration.
///
/// Calls `Initialize::Fn(None)`, which installs a default generator only if
/// none is installed yet.
pub fn initialize() -> crate::Result<()> { Initialize::Fn(None) }

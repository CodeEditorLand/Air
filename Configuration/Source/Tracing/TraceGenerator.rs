//! # Tracing::TraceGenerator: the span store and the sampling decision
//!
//! ## What this is
//!
//! Creates spans, records their events and attributes, completes them, and
//! answers whether a given trace should be sampled at all. It also mints trace
//! and span ids and parses an incoming W3C trace context.
//!
//! ## What it refuses
//!
//! - An invalid sampling configuration: `with_sampling` validates before it
//!   installs, so a rate outside 0.0-1.0 is an error rather than a silent
//!   clamp.
//! - A missing span: `get_span` returns a `Result`, so asking for a span that
//!   was never created is an error rather than a defaulted value.
//! - An implicit sampling decision: `should_sample` takes whether the operation
//!   is critical, so the caller states what it is sampling for instead of the
//!   rate being applied blindly.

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

/// Trace ID generator and manager with sampling support
#[derive(Debug, Clone)]
pub struct TraceGenerator {
	trace_spans:Arc<BBTreeMap<String, TraceSpan>>,

	sampling_config:Arc<RwLock<SamplingConfig>>,
}

impl TraceGenerator {
	/// Create a new trace generator with default sampling
	pub fn new() -> Self {
		Self {
			trace_spans:Arc::new(BBTreeMap::new()),

			sampling_config:Arc::new(RwLock::new(SamplingConfig::default())),
		}
	}

	/// Create a new trace generator with custom sampling
	pub fn with_sampling(sampling_config:SamplingConfig) -> Result<Self> {
		sampling_config.validate().map_err(|e| {
			AirError::Internal(format!("Invalid sampling config: {}", e))
		})?;

		Ok(Self {
			trace_spans:Arc::new(BBTreeMap::new()),
			sampling_config:Arc::new(RwLock::new(sampling_config)),
		})
	}

	/// Generate a new trace ID with panic recovery
	pub fn generate_trace_id() -> String {
		std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())
			.unwrap_or_else(|e| {
				dev_log!(
					"air",
					"error: [Tracing] Panic in generate_trace_id, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			})
	}

	/// Generate a new span ID
	pub fn generate_span_id() -> String {
		std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())
			.unwrap_or_else(|e| {
				dev_log!(
					"air",
					"error: [Tracing] Panic in generate_span_id, using \
					 fallback: {:?}",
					e
				);

				format!("{:x}", rand::random::<u64>())
			})
	}

	/// Determine if a trace should be sampled based on configuration
	pub async fn should_sample(&self, is_critical:bool) -> bool {
		let config = self.sampling_config.read().await;

		let rate = if is_critical {
			config.critical_sample_rate
		} else {
			config.sample_rate
		};

		rand::random::<f64>() < rate
	}

	/// Parse W3C Trace Context header
	pub fn parse_trace_context(header:&str) -> Result<PropagationContext> {
		let parts:Vec<&str> = header.split(';').collect();

		let mut trace_id = String::new();

		let mut parent_span_id = None;

		for part in parts {
			let kv:Vec<&str> = part.split('=').collect();

			if kv.len() != 2 {
				continue;
			}

			match kv[0].trim() {
				"traceparent" => {
					let trace_parent:Vec<&str> =
						kv[1].trim().split('-').collect();

					if trace_parent.len() >= 2 {
						trace_id = trace_parent[1].to_string();

						if trace_parent.len() >= 3 {
							parent_span_id = Some(trace_parent[2].to_string());
						}
					}
				},

				_ => {},
			}
		}

		if trace_id.is_empty() {
			return Err(AirError::Internal(
				"Invalid trace context header".to_string(),
			));
		}

		Ok(PropagationContext {
			TraceID:trace_id,
			SpanID:Self::generate_span_id(),
			CorrelationID:crate::Utility::GenerateRequestID(),
			ParentSpanID:parent_span_id,
		})
	}

	/// Create a new trace span with optional sampling check
	pub async fn create_span(
		&self,

		trace_id:String,

		operation_name:impl Into<String>,

		parent_span_id:Option<String>,

		attributes:Option<HashMap<String, String>>,
	) -> Result<TraceSpan> {
		let span_id = Self::generate_span_id();

		let operation_name = operation_name.into();

		let span = TraceSpan {
			span_id:span_id.clone(),

			trace_id:trace_id.clone(),

			parent_span_id:parent_span_id.clone(),

			operation_name:operation_name.clone(),

			start_time:crate::Utility::CurrentTimestamp(),

			end_time:None,

			status:SpanStatus::Started,

			attributes:A!(attributes |> Default),

			events:Vec::new(),

			error:None,

			duration_ms:None,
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

	/// Add an event to a span
	pub async fn add_span_event(
		&self,

		span_id:&str,

		event_name:impl Into<String>,

		attributes:HashMap<String, String>,
	) -> Result<()> {
		let event = SpanEvent {
			timestamp:crate::Utility::CurrentTimestamp(),

			name:event_name.into(),

			attributes:self.sanitize_attributes(attributes),
		};

		match self.trace_spans.update(span_id, |_, span| {
			span.events.push(event);
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Mark a span as active
	pub async fn mark_span_active(&self, span_id:&str) -> Result<()> {
		match self.trace_spans.update(span_id, |_, span| {
			span.status = SpanStatus::Active;
		}) {
			Some(()) => Ok(()),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Complete a span with optional error
	pub async fn complete_span(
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

			span.error = error.map(|e| self.sanitize_error_message(&e));

			span.duration_ms.unwrap_or(0)
		});

		match Updated {
			Some(Duration) => Ok(Duration),

			None => {
				Err(AirError::Internal(format!("Span not found: {}", span_id)))
			},
		}
	}

	/// Add attribute to a span
	pub async fn add_span_attribute(
		&self,

		span_id:&str,

		key:String,

		value:String,
	) -> Result<()> {
		self.add_span_attributes(span_id, HashMap::from([(key, value)])).await
	}

	/// Add multiple attributes to a span
	pub async fn add_span_attributes(
		&self,

		span_id:&str,

		attributes:HashMap<String, String>,
	) -> Result<()> {
		let sanitized = self.sanitize_attributes(attributes);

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

	/// Get a span by ID
	pub async fn get_span(&self, span_id:&str) -> Result<TraceSpan> {
		self.trace_spans.read(span_id, |_, span| span.clone()).ok_or_else(
			|| AirError::Internal(format!("Span not found: {}", span_id)),
		)
	}

	/// Get all spans for a trace
	pub async fn get_trace_spans(
		&self,

		trace_id:&str,
	) -> Result<Vec<TraceSpan>> {
		let mut Spans = Vec::new();

		let _ = self.trace_spans.scan::<String, ()>(.., |_, span| {
			if span.trace_id == trace_id {
				Spans.push(span.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Ok(Spans)
	}

	/// Get trace metadata
	pub async fn get_trace_metadata(
		&self,

		trace_id:&str,
	) -> Result<TraceMetadata> {
		let trace_spans = self.get_trace_spans(trace_id).await?;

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
			trace_id:trace_id.to_string(),
			root_span_id:root_span.span_id.clone(),
			total_spans:trace_spans.len(),
			root_operation:root_span.operation_name.clone(),
			start_time:root_span.start_time,
			end_time,
			total_duration_ms,
			status,
		})
	}

	/// Export trace in JSON format
	pub async fn export_trace(&self, trace_id:&str) -> Result<String> {
		let spans = self.get_trace_spans(trace_id).await?;

		let metadata = self.get_trace_metadata(trace_id).await?;

		let export = serde_json::json!({
			"metadata": metadata,
			"spans": spans,
		});

		serde_json::to_string_pretty(&export).map_err(|e| {
			AirError::Serialization(format!("Failed to export trace: {}", e))
		})
	}

	/// Clean up old spans (older than specified milliseconds)
	pub async fn cleanup_old_spans(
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

	/// Get trace statistics
	pub async fn get_statistics(&self) -> TraceStatistics {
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
			total_traces:trace_ids.len() as u64,

			total_spans,

			completed_spans,

			failed_spans,

			in_progress_spans,
		}
	}

	/// Sanitize attributes to remove sensitive data
	fn sanitize_attributes(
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

	/// Sanitize error messages to remove sensitive data
	fn sanitize_error_message(&self, message:&str) -> String {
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
/// Compatibility wrapper with no callers in the tree; it exists so an external
/// caller can initialise without naming a sampling config. Kept rather than
/// removed because it is public API.
pub fn initialize() -> crate::Result<()> { Initialize::Fn(None) }

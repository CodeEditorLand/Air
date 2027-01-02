//! # LibraryAir::Tracing::TraceGenerator::Methods::Identity::ParseTraceContext: parse a W3C `traceparent` value from a trace context header

impl TracingTraceGenerator {
	/// Parse a W3C `traceparent` value from a trace context header.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the header contains no
	/// `traceparent` or its value is not a valid W3C `traceparent`
	/// (`00-<32 hex>-<16 hex>-<2 hex>`).
	pub fn ParseTraceContext(header: &str) -> Result<PropagationContext> {
		let mut trace_id: Option<String> = None;

		let mut parent_span_id: Option<String> = None;

		for part in {
			let Eliminated: Vec<&str> = header.split(';').collect();

			Eliminated
		} {
			let kv: Vec<&str> = part.split('=').collect();

			if kv.len() != 2 {
				continue;
			}

			match kv[0].trim() {
				"traceparent" => {
					let trace_parent: Vec<&str> =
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
			CorrelationID: crate::Utility::GenerateRequestID(),
			ParentSpanID: parent_span_id,
			SpanID: Self::GenerateSpanID(),
			TraceID: trace_id,
		})
	}
}

use crate::{
	AirError,
	Result,
	Tracing::{
		PropagationContext::PropagationContext::PropagationContextPropagationContext as PropagationContext,
		TraceGenerator::TracingTraceGenerator,
	},
};
use super::{IsHexID::Fn as IsHexID, IsValidID::Fn as IsValidID};

//! # LibraryAir::Tracing::TraceGenerator::Methods::Query::ExportTrace: export a trace as pretty-printed JSON with `metadata` and `spans`

impl TracingTraceGenerator {
	/// Export a trace as pretty-printed JSON with `metadata` and `spans`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the trace is missing and
	/// `AirError::Serialization` when JSON serialization fails.
	pub async fn ExportTrace(&self, trace_id: &str) -> Result<String> {
		let spans = self.GetTraceSpans(trace_id).await?;

		serde_json::to_string_pretty(&serde_json::json!({
			"metadata": self.GetTraceMetadata(trace_id).await?,
			"spans": spans,
		}))
		.map_err(|e| {
			AirError::Serialization(format!("Failed to export trace: {}", e))
		})
	}
}

use crate::{AirError, Result, Tracing::TraceGenerator::TracingTraceGenerator};

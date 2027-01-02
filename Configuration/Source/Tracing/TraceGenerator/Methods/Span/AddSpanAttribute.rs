//! # LibraryAir::Tracing::TraceGenerator::Methods::Span::AddSpanAttribute: add one attribute to a span

impl TracingTraceGenerator {
	/// Add one attribute to a span.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `<span_id>` is unknown.
	pub async fn AddSpanAttribute(
		&self,

		span_id: &str,

		key: String,

		value: String,
	) -> Result<()> {
		self.AddSpanAttributes(span_id, BBTreeMap::from([(key, value)])).await
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{AirError, Result, Tracing::TraceGenerator::TracingTraceGenerator};

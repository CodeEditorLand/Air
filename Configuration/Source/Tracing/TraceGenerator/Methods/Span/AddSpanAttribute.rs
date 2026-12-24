impl Struct {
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
}

use std::collections::HashMap;

use crate::AirError;
use crate::Result;
use crate::Tracing::TraceGenerator::Struct;

//! # Air::Client::AirServiceProvider::GetMetrics: daemon metrics
//!
//! ## What this is
//!
//! Fetches daemon metrics with an optional type filter (`None` returns all;
//! common values `"performance"`, `"resources"`, `"requests"`), using a
//! generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::{AirClient::AirMetrics, AirServiceProvider::AirServiceProvider},
	dev_log,
};

impl AirServiceProvider {
	/// Fetches daemon metrics. `metric_type` of `None` returns all
	/// counters; common values are `"performance"`, `"resources"`,
	/// `"requests"`.
	pub async fn GetMetrics(
		&self,

		metric_type:Option<String>,
	) -> Result<AirMetrics::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetMetrics (request_id: {})",
			RequestID
		);

		self.client.GetMetrics(RequestID, metric_type).await
	}
}

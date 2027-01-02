//! # LibraryAir::Client::AirServiceProvider::Status::GetMetrics: daemon metrics
//!
//! ## Contract
//!
//! - `GetMetrics(<MetricType>) -> Result<AirMetrics::DTOAirMetrics, AirError>`:
//!   generates a request id and fetches daemon metrics with an optional type
//!   filter (`None` requests all; daemon values `""`, `"performance"`,
//!   `"requests"`).
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Forwards the client's key mapping, which reads keys the daemon does not
//!   emit; see `AirClient::GetMetrics`.

impl AirServiceProvider {
	/// Fetches daemon metrics. `metric_type` of `None` requests all
	/// counters; the daemon recognizes `""`, `"performance"` and `"requests"`.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn GetMetrics(
		&self,

		metric_type: Option<String>,
	) -> Result<AirMetrics::DTOAirMetrics, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetMetrics (request_id: {})",
			RequestID
		);

		self.client.GetMetrics(RequestID, metric_type).await
	}
}

use crate::{
	AirError,
	Client::{
		AirClient::DTO::AirMetrics,
		AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	},
	dev_log,
};

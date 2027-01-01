//! # LibraryAir::Client::AirClient::RPC::Status::GetMetrics: metrics snapshot
//!
//! ## Contract
//!
//! - `GetMetrics(<RequestID>, <MetricType>) ->
//!   Result<AirMetrics::DTOAirMetrics, AirError>`: fetches a metrics string map
//!   and extracts five named keys, parsing each as `f64` and defaulting missing
//!   or unparseable entries to `0.0`.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - The daemon's `get_metrics` emits `uptime_seconds`, `total_requests`,
//!   `successful_requests`, `failed_requests` and `average_response_time_ms`
//!   for `""`/`"performance"`, and `ActiveRequests` for `"requests"`; it emits
//!   none of the keys read here (`average_response_time`, `cpu_usage_percent`,
//!   `disk_usage_mb`, `memory_usage_mb`, `network_usage_mbps`), so every
//!   `AirMetrics` field is `0.0` against the current daemon.
//! - The `metric_type` filter only recognizes `""` (all), `"performance"` and
//!   `"requests"`; any other value yields an empty map.

impl AirClient {
	/// Gets metrics from the Air daemon.
	///
	/// `metric_type` of `None` requests all metrics; the daemon recognizes
	/// `""` (all), `"performance"` and `"requests"`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails.
	pub async fn GetMetrics(
		&self,

		request_id: String,

		metric_type: Option<String>,
	) -> Result<AirMetrics::DTOAirMetrics, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Getting metrics (type: {:?})",
			metric_type.as_deref()
		);

		let RequestPayload = MetricsRequest {
			metric_type: A!(metric_type |> Default),

			request_id,
		};

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard.get_metrics(Request::new(RequestPayload)).await {
			Ok(Response) => {
				let Response = Response.into_inner();

				dev_log!("grpc", "[AirClient] Metrics retrieved");

				Ok(AirMetrics::DTOAirMetrics {
					average_response_time: A!(Metric(
						Response.metrics,
						"average_response_time"
					)),

					cpu_usage_percent: A!(Metric(
						Response.metrics,
						"cpu_usage_percent"
					)),

					disk_usage_mb: A!(Metric(
						Response.metrics,
						"disk_usage_mb"
					)),

					memory_usage_mb: A!(Metric(
						Response.metrics,
						"memory_usage_mb"
					)),

					network_usage_mbps: A!(Metric(
						Response.metrics,
						"network_usage_mbps"
					)),
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Get metrics RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Get metrics RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{ClientAirClient as AirClient, DTO::AirMetrics},
	Vine::Generated::air::MetricsRequest,
	dev_log,
};

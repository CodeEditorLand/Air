//! # Air::Client::AirClient::GetMetrics: metrics snapshot
//!
//! ## What this is
//!
//! Fetches a metrics snapshot as a string map and extracts the canonical
//! numeric `AirMetrics` fields by name, parsing each as `f64` and defaulting
//! missing or unparseable entries to `0.0`.
//!
//! ## What it refuses
//!
//! - An uninitialised client: returns `AirError::Network`; RPC failures return
//!   `AirError`.

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{AirClient, AirMetrics},
	Vine::Generated::air::MetricsRequest,
	dev_log,
};

impl AirClient {
	/// Gets metrics from the Air daemon.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `metric_type` - optional filter (`"performance"` / `"resources"` /
	///   `"requests"`). `None` requests the full metric set.
	pub async fn GetMetrics(
		&self,

		request_id:String,

		metric_type:Option<String>,
	) -> Result<AirMetrics::Struct, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Getting metrics (type: {:?})",
			metric_type.as_deref()
		);

		let RequestPayload = MetricsRequest {
			metric_type:A!(metric_type |> Default),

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

				let Metrics = AirMetrics::Struct {
					average_response_time:A!(Metric(
						Response.metrics,
						"average_response_time"
					)),

					cpu_usage_percent:A!(Metric(
						Response.metrics,
						"cpu_usage_percent"
					)),

					disk_usage_mb:A!(Metric(Response.metrics, "disk_usage_mb")),

					memory_usage_mb:A!(Metric(
						Response.metrics,
						"memory_usage_mb"
					)),

					network_usage_mbps:A!(Metric(
						Response.metrics,
						"network_usage_mbps"
					)),
				};

				Ok(Metrics)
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

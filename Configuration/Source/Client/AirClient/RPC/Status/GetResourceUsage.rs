//! # LibraryAir::Client::AirClient::RPC::Status::GetResourceUsage: resource snapshot
//!
//! ## Contract
//!
//! - `GetResourceUsage(<RequestID>) ->
//!   Result<ResourceUsage::DTOResourceUsageRow, AirError>`: fetches memory,
//!   CPU, disk and network usage from the daemon.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - `thread_count` and `open_file_handles` are always `0` because
//!   `ResourceUsageResponse` does not carry them.

impl AirClient {
	/// Gets daemon resource-usage stats.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised, the RPC
	/// fails, or the daemon reports a non-empty `error`.
	pub async fn GetResourceUsage(
		&self,

		request_id: String,
	) -> Result<ResourceUsage::DTOResourceUsageRow, AirError> {
		dev_log!("grpc", "[AirClient] Getting resource usage");

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.get_resource_usage(Request::new(ResourceUsageRequest {
				request_id,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if !Response.error.is_empty() {
					dev_log!(
						"grpc",
						"error: [AirClient] Get resource usage daemon error: {}",
						Response.error
					);

					return Err(AirError::Network(format!(
						"Get resource usage daemon error: {}",
						Response.error
					)));
				}

				dev_log!("grpc", "[AirClient] Resource usage retrieved");

				Ok(ResourceUsage::DTOResourceUsageRow {
					cpu_usage_percent: Response.cpu_usage_percent,
					disk_usage_mb: Response.disk_usage_mb,
					memory_usage_mb: Response.memory_usage_mb,
					network_usage_mbps: Response.network_usage_mbps,
					open_file_handles: 0,
					thread_count: 0,
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Get resource usage RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Get resource usage RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{ClientAirClient as AirClient, DTO::ResourceUsage},
	Vine::Generated::air::ResourceUsageRequest,
	dev_log,
};

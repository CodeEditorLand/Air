//! # LibraryAir::Client::AirClient::Rpc::Status::GetStatus: daemon status snapshot
//!
//! ## Contract
//!
//! - `GetStatus(<RequestID>) -> Result<AirStatus::Struct, AirError>`: fetches
//!   the daemon's version, uptime, request counters, average response time,
//!   memory/CPU usage and active requests.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - `StatusResponse` carries no `error` field; daemon-side failures surface
//!   only as an RPC `Status`.
//! - `average_response_time` is forwarded as the daemon's raw value without
//!   unit conversion.

impl AirClient {
	/// Gets the Air daemon status snapshot.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails.
	pub async fn GetStatus(
		&self,

		request_id:String,
	) -> Result<AirStatus::Struct, AirError> {
		dev_log!("grpc", "[AirClient] Getting Air daemon status");

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.get_status(Request::new(StatusRequest { request_id }))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				dev_log!(
					"grpc",
					"[AirClient] Status retrieved. Active requests: {}",
					Response.active_requests
				);

				Ok(AirStatus::Struct {
					active_requests:Response.active_requests,
					average_response_time:Response.average_response_time,
					cpu_usage_percent:Response.cpu_usage_percent,
					failed_requests:Response.failed_requests,
					memory_usage_mb:Response.memory_usage_mb,
					successful_requests:Response.successful_requests,
					total_requests:Response.total_requests,
					uptime_seconds:Response.uptime_seconds,
					version:Response.version,
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Get status RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Get status RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::Dto::AirStatus;
use crate::Vine::Generated::air::StatusRequest;
use crate::dev_log;

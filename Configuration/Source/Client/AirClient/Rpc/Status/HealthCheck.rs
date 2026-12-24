//! # LibraryAir::Client::AirClient::Rpc::Status::HealthCheck: liveness probe
//!
//! ## Contract
//!
//! - `HealthCheck() -> Result<bool, AirError>`: pings the Air daemon and
//!   returns its `healthy` flag.
//! - Refuses an uninitialised client with `AirError::Network("Air client not
//!   initialized")` and RPC failures with `AirError::Network` (mechanism:
//!   `Result`, `match`).
//!
//! ## Limits
//!
//! - Reports only the daemon's boolean answer; use `GetStatus` for runtime
//!   detail.

impl AirClient {
	/// Performs a health check on the Air daemon.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails.
	pub async fn HealthCheck(&self) -> Result<bool, AirError> {
		dev_log!("grpc", "[AirClient] Performing health check");

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.health_check(Request::new(HealthCheckRequest {}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				dev_log!(
					"grpc",
					"[AirClient] Health check result: {}",
					Response.healthy
				);

				Ok(Response.healthy)
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Health check RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Health check RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Vine::Generated::air::HealthCheckRequest;
use crate::dev_log;

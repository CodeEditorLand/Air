//! # LibraryAir::Client::AirClient::Rpc::Status::Restart: request a daemon restart
//!
//! ## Contract
//!
//! - `Restart(<RequestID>, <Service>, <Force>) -> Result<String, AirError>`:
//!   sends a restart request; an empty service asks the daemon to shut down and
//!   relaunch, while a named service is refused by the daemon with `success ==
//!   false`.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`,
//!   and a response with `success == false` with `AirError::ServiceUnavailable`
//!   carrying the daemon's message (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - Returns as soon as the daemon accepts the request; the caller does not
//!   wait for the relaunched daemon to become reachable.

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Vine::Generated::air::RestartRequest;
use crate::dev_log;

impl AirClient {
	/// Ask the daemon to restart.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails, and `AirError::ServiceUnavailable` when the daemon refuses the
	/// request (for example a named service).
	pub async fn Restart(
		&self,

		request_id:String,

		service:Option<String>,

		force:bool,
	) -> Result<String, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Requesting daemon restart (service: {:?}, force: \
			 {})",
			service,
			force
		);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.restart(Request::new(RestartRequest {
				force,
				request_id,
				service:service.unwrap_or_default(),
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if Response.success {
					let Message = if Response.message.is_empty() {
						"Restart requested".to_string()
					} else {
						Response.message
					};

					dev_log!(
						"grpc",
						"[AirClient] Restart accepted: {}",
						Message
					);

					Ok(Message)
				} else {
					let Message = if Response.error.is_empty() {
						Response.message
					} else {
						Response.error
					};

					dev_log!(
						"grpc",
						"error: [AirClient] Restart refused: {}",
						Message
					);

					Err(AirError::ServiceUnavailable(Message))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Restart RPC error: {}",
					Status
				);

				Err(AirError::Network(format!("Restart RPC error: {}", Status)))
			},
		}
	}
}

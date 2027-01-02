//! # LibraryAir::Client::AirServiceProvider::Status::Restart: request a daemon restart
//!
//! ## Contract
//!
//! - `Restart(<Service>, <Force>) -> Result<String, AirError>`: generates a
//!   request id and forwards the restart request to `AirClient::Restart`.
//! - Refuses by forwarding the client's `AirError`, including
//!   `AirError::ServiceUnavailable` when the daemon refuses the request
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the relaunched daemon to come back up.

impl AirServiceProvider {
	/// Ask the daemon to restart, optionally naming a service and forcing the
	/// operation.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails or the daemon
	/// refuses the request.
	pub async fn Restart(
		&self,

		service: Option<String>,

		force: bool,
	) -> Result<String, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] Restart (request_id: {}, service: {:?}, \
			 force: {})",
			RequestID,
			service,
			force
		);

		self.client.Restart(RequestID, service, force).await
	}
}

use crate::{
	AirError,
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	dev_log,
};

//! # LibraryAir::Client::AirServiceProvider::Status::GetStatus: daemon status snapshot
//!
//! ## Contract
//!
//! - `GetStatus() -> Result<AirStatus::DTOAirStatus, AirError>`: generates a
//!   request id and fetches the Air daemon's runtime status snapshot.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Adds only request-id generation and logging; the client owns the response
//!   mapping.

impl AirServiceProvider {
	/// Fetches the daemon's runtime status snapshot.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn GetStatus(&self) -> Result<AirStatus::DTOAirStatus, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetStatus (request_id: {})",
			RequestID
		);

		self.client.GetStatus(RequestID).await
	}
}

use crate::{
	AirError,
	Client::{
		AirClient::DTO::AirStatus,
		AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	},
	dev_log,
};

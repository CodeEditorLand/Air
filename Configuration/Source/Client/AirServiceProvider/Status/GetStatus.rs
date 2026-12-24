//! # LibraryAir::Client::AirServiceProvider::GetStatus: daemon status snapshot
//!
//! ## Contract
//!
//! - `GetStatus() -> Result<AirStatus::Struct, AirError>`: generates a request
//!   id and fetches the Air daemon's runtime status snapshot.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Adds only request-id generation and logging; the client owns the response
//!   mapping.

use crate::AirError;
use crate::Client::AirClient::Dto::AirStatus;
use crate::Client::AirServiceProvider::Struct as AirServiceProvider;
use crate::dev_log;

impl AirServiceProvider {
	/// Fetches the daemon's runtime status snapshot.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn GetStatus(&self) -> Result<AirStatus::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetStatus (request_id: {})",
			RequestID
		);

		self.client.GetStatus(RequestID).await
	}
}

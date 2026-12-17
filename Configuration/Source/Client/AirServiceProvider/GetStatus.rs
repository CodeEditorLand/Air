//! # Air::Client::AirServiceProvider::GetStatus: daemon status snapshot
//!
//! ## What this is
//!
//! Fetches the Air daemon's runtime status through the client with a
//! generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::{AirClient::AirStatus, AirServiceProvider::AirServiceProvider},
	dev_log,
};

impl AirServiceProvider {
	/// Fetches the daemon's runtime status snapshot.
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

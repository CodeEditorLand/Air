//! # LibraryAir::Client::AirServiceProvider::GetResourceUsage: resource snapshot
//!
//! ## Contract
//!
//! - `GetResourceUsage() -> Result<ResourceUsage::Struct, AirError>`: generates
//!   a request id and returns the daemon's current resource-usage snapshot.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Forwards the client's response mapping, where `thread_count` and
//!   `open_file_handles` are always `0`.

use crate::AirError;
use crate::Client::AirClient::Dto::ResourceUsage;
use crate::Client::AirServiceProvider::Struct as AirServiceProvider;
use crate::dev_log;

impl AirServiceProvider {
	/// Returns the daemon's current resource-usage snapshot.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn GetResourceUsage(
		&self,
	) -> Result<ResourceUsage::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetResourceUsage (request_id: {})",
			RequestID
		);

		self.client.GetResourceUsage(RequestID).await
	}
}

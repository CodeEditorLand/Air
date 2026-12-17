//! # Air::Client::AirServiceProvider::GetResourceUsage: resource snapshot
//!
//! ## What this is
//!
//! Returns the daemon's current resource-usage snapshot through the client
//! with a generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::{
		AirClient::ResourceUsage,
		AirServiceProvider::AirServiceProvider,
	},
	dev_log,
};

impl AirServiceProvider {
	/// Returns the daemon's current resource-usage snapshot.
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

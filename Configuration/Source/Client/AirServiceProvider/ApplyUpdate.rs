//! # Air::Client::AirServiceProvider::ApplyUpdate: install an update
//!
//! ## What this is
//!
//! Tells the Air daemon to install the update package at `update_path`,
//! tagged with `version`, using a generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::AirServiceProvider::AirServiceProvider,
	dev_log,
};

impl AirServiceProvider {
	/// Applies the update package at `update_path` and tags it with
	/// `version` for the daemon's bookkeeping.
	pub async fn ApplyUpdate(
		&self,

		version:String,

		update_path:String,
	) -> Result<(), AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] ApplyUpdate (request_id: {})",
			RequestID
		);

		self.client.ApplyUpdate(RequestID, version, update_path).await
	}
}

//! # LibraryAir::Client::AirServiceProvider::Updates::ApplyUpdate: install an update
//!
//! ## Contract
//!
//! - `ApplyUpdate(<Version>, <UpdatePath>) -> Result<(), AirError>`: generates
//!   a request id and asks the daemon to install the update package at
//!   `<UpdatePath>`, tagged with `<Version>`.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Adds only request-id generation and logging; validation belongs to the
//!   daemon.

impl AirServiceProvider {
	/// Applies the update package at `update_path` and tags it with
	/// `version` for the daemon's bookkeeping.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn ApplyUpdate(
		&self,

		version: String,

		update_path: String,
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

use crate::{
	AirError,
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	dev_log,
};

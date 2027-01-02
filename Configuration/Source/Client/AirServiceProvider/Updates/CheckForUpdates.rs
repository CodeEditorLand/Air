//! # LibraryAir::Client::AirServiceProvider::Updates::CheckForUpdates: probe for an update
//!
//! ## Contract
//!
//! - `CheckForUpdates(<CurrentVersion>, <Channel>) ->
//!   Result<Option<UpdateInfo::DTOUpdateInfo>, AirError>`: generates a request
//!   id and checks for an update on `<Channel>`, returning `Ok(Some(info))`
//!   when offered and `Ok(None)` when none is available.
//! - Refuses by forwarding the client's `AirError`; no update is `Ok(None)`,
//!   not an error (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - Channel spelling is forwarded to the daemon without local validation.

impl AirServiceProvider {
	/// Checks for an available update on the given channel
	/// (`"stable"` / `"beta"` / `"nightly"`).
	///
	/// Returns `Ok(Some(info))` when an update is offered and
	/// `Ok(None)` when the daemon reports no update.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn CheckForUpdates(
		&self,

		current_version: String,

		channel: String,
	) -> Result<Option<UpdateInfo::DTOUpdateInfo>, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] CheckForUpdates (request_id: {})",
			RequestID
		);

		let Info = self
			.client
			.CheckForUpdates(RequestID, current_version, channel)
			.await?;

		if Info.update_available { Ok(Some(Info)) } else { Ok(None) }
	}
}

use crate::{
	AirError,
	Client::{
		AirClient::DTO::UpdateInfo,
		AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	},
	dev_log,
};

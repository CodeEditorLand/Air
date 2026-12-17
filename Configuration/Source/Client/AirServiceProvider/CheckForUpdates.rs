//! # Air::Client::AirServiceProvider::CheckForUpdates: probe for an update
//!
//! ## What this is
//!
//! Checks for an available update on a channel (`stable`/`beta`/`nightly`)
//! and collapses `update_available == false` into `Ok(None)` so callers can
//! match `Some(info)`.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure; no update is
//!   `Ok(None)`, not an error.

use crate::{
	AirError,
	Client::{AirClient::UpdateInfo, AirServiceProvider::AirServiceProvider},
	dev_log,
};

impl AirServiceProvider {
	/// Checks for an available update on the given channel
	/// (`"stable"` / `"beta"` / `"nightly"`).
	///
	/// Returns `Ok(Some(info))` when an update is offered and
	/// `Ok(None)` when the daemon reports no update.
	pub async fn CheckForUpdates(
		&self,

		current_version:String,

		channel:String,
	) -> Result<Option<UpdateInfo::Struct>, AirError> {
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

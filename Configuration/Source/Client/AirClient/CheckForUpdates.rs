//! # Air::Client::AirClient::CheckForUpdates: query for updates
//!
//! ## What this is
//!
//! Queries `UpdateService` for available updates on a channel
//! (`stable`/`beta`/`nightly`) and maps the wire response into
//! `UpdateInfo::Struct`.
//!
//! ## What it refuses
//!
//! - An uninitialised client: returns `AirError::Network`; tonic transport or
//!   status failures return `AirError::Network`.

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{AirClient, UpdateInfo},
	Vine::Generated::air::UpdateCheckRequest,
	dev_log,
};

impl AirClient {
	/// Checks for available updates.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `current_version` - the currently-running application version.
	/// - `channel` - update channel (`"stable"`, `"beta"`, `"nightly"`).
	pub async fn CheckForUpdates(
		&self,

		request_id:String,

		current_version:String,

		channel:String,
	) -> Result<UpdateInfo::Struct, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Checking for updates for version '{}'",
			current_version
		);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.check_for_updates(Request::new(UpdateCheckRequest {
				channel,
				current_version,
				request_id,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				dev_log!(
					"grpc",
					"[AirClient] Update check completed. Update available: {}",
					Response.update_available
				);

				Ok(UpdateInfo::Struct {
					download_url:Response.download_url,
					release_notes:Response.release_notes,
					update_available:Response.update_available,
					version:Response.version,
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Check for updates RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Check for updates RPC error: {}",
					Status
				)))
			},
		}
	}
}

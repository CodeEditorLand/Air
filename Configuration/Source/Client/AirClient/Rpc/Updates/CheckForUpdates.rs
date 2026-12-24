//! # LibraryAir::Client::AirClient::Rpc::Updates::CheckForUpdates: query for updates
//!
//! ## Contract
//!
//! - `CheckForUpdates(<RequestID>, <CurrentVersion>, <Channel>) ->
//!   Result<UpdateInfo::Struct, AirError>`: calls
//!   `UpdateService.CheckForUpdates` and maps `update_available`, `version`,
//!   `download_url` and `release_notes` into `UpdateInfo::Struct`.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Does not download or apply the update; it returns the daemon's report
//!   verbatim.

impl AirClient {
	/// Checks for available updates.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `current_version` - the currently-running application version.
	/// - `channel` - update channel (`"stable"`, `"beta"`, `"nightly"`).
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised or the RPC
	///   fails.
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

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::Dto::UpdateInfo;
use crate::Vine::Generated::air::UpdateCheckRequest;
use crate::dev_log;

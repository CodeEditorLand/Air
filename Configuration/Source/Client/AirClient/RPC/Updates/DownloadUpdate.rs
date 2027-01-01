//! # LibraryAir::Client::AirClient::RPC::Updates::DownloadUpdate: download an update package
//!
//! ## Contract
//!
//! - `DownloadUpdate(<RequestID>, <URL>, <DestinationPath>, <Checksum>,
//!   <Headers>) -> Result<FileInfo::DTOFileInfo, AirError>`: calls
//!   `UpdateService.DownloadUpdate` with a `DownloadRequest`; returns
//!   `FileInfo::DTOFileInfo` on `success` and `AirError::Network(<Error>)`
//!   otherwise.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Only selects the `download_update` RPC; bandwidth attribution to update
//!   metrics is a daemon concern, and the package is not verified beyond the
//!   forwarded checksum.

impl AirClient {

	/// Downloads an update package.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `url` - HTTPS URL of the update package.
	/// - `destination_path` - local filesystem path the package writes to.
	/// - `checksum` - SHA-256 hex string; empty disables verification.
	/// - `headers` - extra HTTP headers (e.g. `"Authorization"`).
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised, the daemon
	///   reports `success == false`, or the RPC fails.
	pub async fn DownloadUpdate(
		&self,

		request_id:String,

		url:String,

		destination_path:String,

		checksum:String,

		headers:BBTreeMap<String, String>,
	) -> Result<FileInfo::DTOFileInfo, AirError> {
		dev_log!("grpc", "[AirClient] Downloading update from: {}", url);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.download_update(Request::new(DownloadRequest {
				checksum,

				destination_path,

				headers:headers.into_iter().collect(),

				request_id,

				url,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if Response.success {
					dev_log!(
						"grpc",

						"[AirClient] Update downloaded successfully to: {}",

						Response.file_path
					);

					Ok(FileInfo::DTOFileInfo {
						checksum:Response.checksum,
						file_path:Response.file_path,
						file_size:Response.file_size,
					})
				} else {
					dev_log!(
						"grpc",

						"error: [AirClient] Update download failed: {}",

						Response.error
					);

					Err(AirError::Network(Response.error))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",

					"error: [AirClient] Download update RPC error: {}",

					Status
				);

				Err(AirError::Network(format!(
					"Download update RPC error: {}",

					Status
				)))
			},
		}
	}
}


use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{DTO::FileInfo, ClientAirClient as AirClient},
	Vine::Generated::air::DownloadRequest,
	dev_log,
};

use bbtree::unsync::BBTreeMap;

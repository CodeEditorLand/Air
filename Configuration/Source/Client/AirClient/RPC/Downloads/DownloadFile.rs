//! # LibraryAir::Client::AirClient::RPC::Downloads::DownloadFile: download a file to disk
//!
//! ## Contract
//!
//! - `DownloadFile(<RequestID>, <URL>, <DestinationPath>, <Checksum>,
//!   <Headers>) -> Result<FileInfo::DTOFileInfo, AirError>`: calls
//!   `DownloaderService.DownloadFile`; returns `FileInfo::DTOFileInfo` on `success`
//!   and `AirError::Network(<Error>)` otherwise.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Delegates fetching and writing to the daemon; the call returns only after
//!   the RPC completes, and `DownloadStream` is the incremental alternative.

impl AirClient {

	/// Downloads a file.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `url` - HTTPS URL of the file.
	/// - `destination_path` - local filesystem path the file writes to.
	/// - `checksum` - SHA-256 hex string; empty disables verification.
	/// - `headers` - extra HTTP headers.
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised, the daemon
	///   reports `success == false`, or the RPC fails.
	pub async fn DownloadFile(
		&self,

		request_id:String,

		url:String,

		destination_path:String,

		checksum:String,

		headers:BBTreeMap<String, String>,
	) -> Result<FileInfo::DTOFileInfo, AirError> {
		dev_log!("grpc", "[AirClient] Downloading file from: {}", url);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.download_file(Request::new(DownloadRequest {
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

						"[AirClient] File downloaded successfully to: {}",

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

						"error: [AirClient] File download failed: {}",

						Response.error
					);

					Err(AirError::Network(Response.error))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",

					"error: [AirClient] Download file RPC error: {}",

					Status
				);

				Err(AirError::Network(format!(
					"Download file RPC error: {}",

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

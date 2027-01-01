//! # LibraryAir::Client::AirClient::RPC::Indexing::GetFileInfo: extended file metadata
//!
//! ## Contract
//!
//! - `GetFileInfo(<RequestID>, <Path>) ->
//!   Result<ExtendedFileInfo::DTOExtendedFileInfo, AirError>`: fetches extended
//!   metadata for `<Path>` from the daemon: size, MIME type, SHA-256 checksum,
//!   modification time and an `exists` flag.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - `FileInfoResponse.error` is surfaced as `AirError::Network`; no other
//!   field is validated.

impl AirClient {
	/// Gets extended file information for `path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised, the RPC
	/// fails, or the daemon reports a non-empty `error`.
	pub async fn GetFileInfo(
		&self,

		request_id: String,

		path: String,
	) -> Result<ExtendedFileInfo::DTOExtendedFileInfo, AirError> {
		let PathDisplay = path.clone();

		dev_log!("grpc", "[AirClient] Getting file info for: {}", path);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.get_file_info(Request::new(FileInfoRequest { path, request_id }))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if !Response.error.is_empty() {
					dev_log!(
						"grpc",
						"error: [AirClient] Get file info daemon error: {}",
						Response.error
					);

					return Err(AirError::Network(format!(
						"Get file info daemon error: {}",
						Response.error
					)));
				}

				dev_log!(
					"grpc",
					"[AirClient] File info retrieved for: {} (exists: {})",
					PathDisplay,
					Response.exists
				);

				Ok(ExtendedFileInfo::DTOExtendedFileInfo {
					checksum: Response.checksum,
					exists: Response.exists,
					mime_type: Response.mime_type,
					modified_time: Response.modified_time,
					size: Response.size,
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Get file info RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Get file info RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{ClientAirClient as AirClient, DTO::ExtendedFileInfo},
	Vine::Generated::air::FileInfoRequest,
	dev_log,
};

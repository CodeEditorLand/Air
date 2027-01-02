//! # LibraryAir::Client::AirServiceProvider::Indexing::GetFileInfo: extended file metadata
//!
//! ## Contract
//!
//! - `GetFileInfo(<Path>) -> Result<ExtendedFileInfo::DTOExtendedFileInfo,
//!   AirError>`: generates a request id and returns metadata for `<Path>`
//!   (size, MIME type, checksum, modified time, `exists`).
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Forwards the client's response handling; a daemon-side `error` is surfaced
//!   as `AirError::Network`.

impl AirServiceProvider {
	/// Returns metadata for the file at `path` (size, mime type,
	/// checksum, modified time).
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn GetFileInfo(
		&self,

		path: String,
	) -> Result<ExtendedFileInfo::DTOExtendedFileInfo, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetFileInfo (request_id: {}, path: {})",
			RequestID,
			path
		);

		self.client.GetFileInfo(RequestID, path).await
	}
}

use crate::{
	AirError,
	Client::{
		AirClient::DTO::ExtendedFileInfo,
		AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	},
	dev_log,
};

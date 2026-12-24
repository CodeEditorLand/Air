//! # LibraryAir::Client::AirServiceProvider::DownloadFile: generic URL download
//!
//! ## Contract
//!
//! - `DownloadFile(<URL>, <DestinationPath>, <Checksum>) ->
//!   Result<FileInfo::Struct, AirError>`: generates a request id and downloads
//!   `<URL>` to `<DestinationPath>` with an empty header map, forwarding
//!   `<Checksum>` for server-side verification.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Always sends an empty header map; an empty `<Checksum>` skips
//!   verification, and the checksum is not checked locally.

impl AirServiceProvider {
	/// Downloads `url` to `destination_path`. The optional `checksum`
	/// is forwarded for server-side verification; an empty string
	/// skips verification.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn DownloadFile(
		&self,

		url:String,

		destination_path:String,

		checksum:String,
	) -> Result<FileInfo::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] DownloadFile (request_id: {})",
			RequestID
		);

		self.client
			.DownloadFile(
				RequestID,
				url,
				destination_path,
				checksum,
				HashMap::new(),
			)
			.await
	}
}

use std::collections::HashMap;

use crate::AirError;
use crate::Client::AirClient::Dto::FileInfo;
use crate::Client::AirServiceProvider::Struct as AirServiceProvider;
use crate::dev_log;

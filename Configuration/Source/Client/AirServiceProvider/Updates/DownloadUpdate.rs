//! # LibraryAir::Client::AirServiceProvider::DownloadUpdate: fetch an update package
//!
//! ## Contract
//!
//! - `DownloadUpdate(<URL>, <DestinationPath>, <Checksum>) ->
//!   Result<FileInfo::Struct, AirError>`: generates a request id and downloads
//!   an update package to `<DestinationPath>` through the daemon's `AirService`
//!   with an empty header map, forwarding `<Checksum>` as-is.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Always sends an empty header map; an empty `<Checksum>` skips
//!   verification, and the checksum is not checked locally.

use std::collections::HashMap;

use crate::AirError;
use crate::Client::AirClient::Dto::FileInfo;
use crate::Client::AirServiceProvider::Struct as AirServiceProvider;
use crate::dev_log;

impl AirServiceProvider {
	/// Downloads an update package to `destination_path`. The optional
	/// `checksum` is forwarded as-is; an empty string skips
	/// server-side verification.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn DownloadUpdate(
		&self,

		url:String,

		destination_path:String,

		checksum:String,
	) -> Result<FileInfo::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] DownloadUpdate (request_id: {})",
			RequestID
		);

		self.client
			.DownloadUpdate(
				RequestID,
				url,
				destination_path,
				checksum,
				HashMap::new(),
			)
			.await
	}
}

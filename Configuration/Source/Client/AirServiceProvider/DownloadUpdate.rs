//! # Air::Client::AirServiceProvider::DownloadUpdate: fetch an update package
//!
//! ## What this is
//!
//! Downloads an update package to a destination path through Air's
//! `DownloaderService` with an empty header map and a generated request id;
//! an optional checksum is forwarded as-is (empty skips verification).
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use std::collections::HashMap;

use crate::{
	AirError,
	Client::{AirClient::FileInfo, AirServiceProvider::AirServiceProvider},
	dev_log,
};

impl AirServiceProvider {
	/// Downloads an update package to `destination_path`. The optional
	/// `checksum` is forwarded as-is; an empty string skips
	/// server-side verification.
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

//! # Air::Client::AirServiceProvider::DownloadFile: generic URL download
//!
//! ## What this is
//!
//! Downloads a URL to a destination path through Air with an empty header map
//! and a generated request id; an optional checksum is forwarded for
//! server-side verification (empty skips it).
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
	/// Downloads `url` to `destination_path`. The optional `checksum`
	/// is forwarded for server-side verification; an empty string
	/// skips verification.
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

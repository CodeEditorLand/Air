//! # Air::Client::AirServiceProvider::GetFileInfo: extended file metadata
//!
//! ## What this is
//!
//! Returns metadata for a path (size, MIME type, checksum, modified time)
//! through the client with a generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::{
		AirClient::ExtendedFileInfo,
		AirServiceProvider::AirServiceProvider,
	},
	dev_log,
};

impl AirServiceProvider {
	/// Returns metadata for the file at `path` (size, mime type,
	/// checksum, modified time).
	pub async fn GetFileInfo(
		&self,

		path:String,
	) -> Result<ExtendedFileInfo::Struct, AirError> {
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

//! # Air::Client::AirServiceProvider::DownloadStream: streaming download
//!
//! ## What this is
//!
//! Starts a streaming download from `url` with headers and returns the stream
//! wrapper whose items end when `chunk.completed == true`, with a generated
//! request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use std::collections::HashMap;

use crate::{
	AirError,
	Client::{
		AirClient::DownloadStream as DownloadStreamDTO,
		AirServiceProvider::AirServiceProvider,
	},
	dev_log,
};

impl AirServiceProvider {
	/// Starts a streaming download from `url`. The returned wrapper
	/// yields [`DownloadStreamDTO::Struct`] items until
	/// `chunk.completed == true`.
	pub async fn DownloadStream(
		&self,

		url:String,

		headers:HashMap<String, String>,
	) -> Result<DownloadStreamDTO::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] DownloadStream (request_id: {}, url: {})",
			RequestID,
			url
		);

		self.client.DownloadStream(RequestID, url, headers).await
	}
}

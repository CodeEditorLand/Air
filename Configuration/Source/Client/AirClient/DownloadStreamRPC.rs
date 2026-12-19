//! # Air::Client::AirClient::DownloadStreamRPC: start a streaming download
//!
//! ## What this is
//!
//! Initiates a streaming download through `DownloaderService` and returns a
//! `DownloadStream::Struct` yielding chunks via `.next().await` until
//! `chunk.completed == true`; the call returns as soon as the server accepts
//! it, suitable for large files without an intermediate buffer.
//!
//! ## What it refuses
//!
//! - An uninitialised client: returns `AirError::Network`; RPC failures return
//!   `AirError`.

use std::collections::HashMap;

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{AirClient, DownloadStream},
	Vine::Generated::air::DownloadStreamRequest,
	dev_log,
};

impl AirClient {
	/// Starts a streaming download.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `url` - HTTPS URL of the file.
	/// - `headers` - extra HTTP headers (e.g. `"Authorization"`).
	pub async fn DownloadStream(
		&self,

		request_id:String,

		url:String,

		headers:HashMap<String, String>,
	) -> Result<DownloadStream::Struct, AirError> {
		dev_log!("grpc", "[AirClient] Starting stream download from: {}", url);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.download_stream(Request::new(DownloadStreamRequest {
				headers,
				request_id,
				url,
			}))
			.await
		{
			Ok(Response) => {
				dev_log!(
					"grpc",
					"[AirClient] Stream download initiated successfully"
				);

				Ok(DownloadStream::Struct::new(Response.into_inner()))
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Download stream RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Download stream RPC error: {}",
					Status
				)))
			},
		}
	}
}

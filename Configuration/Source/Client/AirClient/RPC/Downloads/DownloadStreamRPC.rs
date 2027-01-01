//! # LibraryAir::Client::AirClient::RPC::Downloads::DownloadStreamRPC: start a streaming download
//!
//! ## Contract
//!
//! - `DownloadStream(<RequestID>, <URL>, <Headers>) ->
//!   Result<DownloadStream::DTODownloadStream, AirError>`: calls
//!   `DownloaderService.DownloadStream` and wraps the returned tonic stream in
//!   `DownloadStream::DTODownloadStream`.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Returns as soon as the server accepts the stream; chunks and mid-stream
//!   errors surface only through `DownloadStream::DTODownloadStream::next`, and
//!   `completed` is not inspected here.

impl AirClient {
	/// Starts a streaming download.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `url` - HTTPS URL of the file.
	/// - `headers` - extra HTTP headers (e.g. `"Authorization"`).
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised or the RPC
	///   fails.
	pub async fn DownloadStream(
		&self,

		request_id: String,

		url: String,

		headers: BBTreeMap<String, String>,
	) -> Result<DownloadStream::DTODownloadStream, AirError> {
		dev_log!("grpc", "[AirClient] Starting stream download from: {}", url);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.download_stream(Request::new(DownloadStreamRequest {
				headers: headers.into_iter().collect(),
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

				Ok(DownloadStream::DTODownloadStream::new(
					Response.into_inner(),
				))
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

use tonic::Request;
use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Client::AirClient::{ClientAirClient as AirClient, DTO::DownloadStream},
	Vine::Generated::air::DownloadStreamRequest,
	dev_log,
};

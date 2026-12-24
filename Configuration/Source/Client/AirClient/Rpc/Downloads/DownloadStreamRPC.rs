//! # LibraryAir::Client::AirClient::Rpc::Downloads::DownloadStreamRPC: start a streaming download
//!
//! ## Contract
//!
//! - `DownloadStream(<RequestID>, <URL>, <Headers>) ->
//!   Result<DownloadStream::Struct, AirError>`: calls
//!   `DownloaderService.DownloadStream` and wraps the returned tonic stream in
//!   `DownloadStream::Struct`.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Returns as soon as the server accepts the stream; chunks and mid-stream
//!   errors surface only through `DownloadStream::Struct::next`, and
//!   `completed` is not inspected here.

use std::collections::HashMap;

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::Dto::DownloadStream;
use crate::Vine::Generated::air::DownloadStreamRequest;
use crate::dev_log;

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

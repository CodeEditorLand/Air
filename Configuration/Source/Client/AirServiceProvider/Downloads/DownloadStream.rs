//! # LibraryAir::Client::AirServiceProvider::DownloadStream: streaming download
//!
//! ## Contract
//!
//! - `DownloadStream(<URL>, <Headers>) -> Result<DownloadStream::Struct,
//!   AirError>`: generates a request id and starts a streaming download from
//!   `<URL>` with `<Headers>`, returning the client's stream wrapper.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Returns the wrapper only; chunk iteration and completion (`chunk.completed
//!   == true`) belong to `AirClient::DownloadStream::Struct`.

use std::collections::HashMap;

use crate::AirError;
use crate::Client::AirClient::Dto::DownloadStream as DownloadStreamDTO;
use crate::Client::AirServiceProvider::Struct as AirServiceProvider;
use crate::dev_log;

impl AirServiceProvider {
	/// Starts a streaming download from `url`. The returned wrapper
	/// yields chunks until `chunk.completed == true`.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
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

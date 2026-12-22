//! # LibraryAir::Client::AirClient::DownloadStream: async download stream wrapper
//!
//! ## Contract
//!
//! - `Struct`: wraps `tonic::codec::Streaming<DownloadStreamResponse>` for
//!   chunk-by-chunk iteration.
//! - `Struct::new(<Stream>) -> Struct`: stores the tonic stream.
//! - `Struct::next() -> Option<Result<DownloadStreamChunk::Struct, AirError>>`:
//!   awaits the next message, maps it to `DownloadStreamChunk::Struct` (`data`
//!   from `chunk`), returns `None` at end of stream, and maps a tonic error to
//!   `AirError::Network`.
//! - Refuses stream failures by yielding `Some(Err(AirError::Network(...)))`
//!   instead of ending the stream (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not retry or resume a failed stream; each `next` awaits one message.

use crate::{
	AirError,
	Client::AirClient::DownloadStreamChunk,
	Vine::Generated::air::DownloadStreamResponse,
	dev_log,
};

/// Async iterator over download stream chunks.
pub struct Struct {

	inner:tonic::codec::Streaming<DownloadStreamResponse>,
}

impl Struct {

	/// Wraps a tonic streaming response.
	pub fn new(Stream:tonic::codec::Streaming<DownloadStreamResponse>) -> Self {
		Self { inner:Stream }
	}

	/// Returns the next chunk from the stream. `None` when the stream ends.
	///
	/// # Errors
	///
	/// Yields `Some(Err(AirError::Network(...)))` when the tonic stream yields
	/// an error; `None` marks normal end of stream.
	pub async fn next(
		&mut self,
	) -> Option<Result<DownloadStreamChunk::Struct, AirError>> {
		match futures_util::stream::StreamExt::next(&mut self.inner).await {
			Some(Ok(Response)) => {
				Some(Ok(DownloadStreamChunk::Struct {
					completed:Response.completed,
					data:Response.chunk,
					downloaded:Response.downloaded,
					error:Response.error,
					total_size:Response.total_size,
				}))
			},

			Some(Err(Error)) => {
				dev_log!(
					"grpc",

					"error: [DownloadStream] Stream error: {}",

					Error
				);

				Some(Err(AirError::Network(format!("Stream error: {}", Error))))
			},

			None => None,
		}
	}
}

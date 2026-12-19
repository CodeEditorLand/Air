//! # Air::Client::AirClient::DownloadStream: async download stream wrapper
//!
//! ## What this is
//!
//! Adapts tonic's streaming API into a `next().await` iterator yielding
//! `DownloadStreamChunk::Struct` items, ending with `None`.
//!
//! ## What it refuses
//!
//! - Stream failures (HTTP/2 frame errors, mid-stream disconnect): surface as
//!   `AirError::Network` rather than being swallowed.

use crate::{
	AirError,
	Client::AirClient::DownloadStreamChunk,
	Vine::Generated::air::DownloadStreamResponse,
	dev_log,
};

pub struct Struct {
	inner:tonic::codec::Streaming<DownloadStreamResponse>,
}

impl Struct {
	pub fn new(Stream:tonic::codec::Streaming<DownloadStreamResponse>) -> Self {
		Self { inner:Stream }
	}

	/// Returns the next chunk from the stream. `None` when the stream ends.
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

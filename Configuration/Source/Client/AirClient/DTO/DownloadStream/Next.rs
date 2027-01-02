//! # LibraryAir::Client::AirClient::DTO::DownloadStream::Next: returns the next chunk from the stream

impl DTODownloadStream {
	/// Returns the next chunk from the stream. `None` when the stream ends.
	///
	/// # Errors
	///
	/// Yields `Some(Err(AirError::Network(...)))` when the tonic stream yields
	/// an error; `None` marks normal end of stream.
	pub async fn next(
		&mut self,
	) -> Option<Result<DownloadStreamChunk::DTODownloadStreamChunk, AirError>>
	{
		match futures_util::stream::StreamExt::next(&mut self.inner).await {
			Some(Ok(Response)) => {
				Some(Ok(DownloadStreamChunk::DTODownloadStreamChunk {
					completed: Response.completed,
					data: Response.chunk,
					downloaded: Response.downloaded,
					error: Response.error,
					total_size: Response.total_size,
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

use crate::{
	AirError,
	Client::AirClient::DTO::{
		DownloadStream::DTODownloadStream,
		DownloadStreamChunk,
	},
	Vine::Generated::air::DownloadStreamResponse,
	dev_log,
};

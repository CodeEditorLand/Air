impl Struct {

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

use crate::{
	AirError,
	Client::AirClient::DTO::{DownloadStream::Struct, DownloadStreamChunk},
	Vine::Generated::air::DownloadStreamResponse,
	dev_log,
};

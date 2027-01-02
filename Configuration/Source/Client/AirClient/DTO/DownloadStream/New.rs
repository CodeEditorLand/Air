//! # LibraryAir::Client::AirClient::DTO::DownloadStream::New: wraps a tonic streaming response

impl DTODownloadStream {
	/// Wraps a tonic streaming response.
	pub fn new(
		Stream: tonic::codec::Streaming<DownloadStreamResponse>,
	) -> Self {
		Self { inner: Stream }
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

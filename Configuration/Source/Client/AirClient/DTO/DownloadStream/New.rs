impl Struct {

	/// Wraps a tonic streaming response.
	pub fn new(Stream:tonic::codec::Streaming<DownloadStreamResponse>) -> Self {
		Self { inner:Stream }
	}
}

use crate::{
	AirError,
	Client::AirClient::DTO::{DownloadStream::Struct, DownloadStreamChunk},
	Vine::Generated::air::DownloadStreamResponse,
	dev_log,
};

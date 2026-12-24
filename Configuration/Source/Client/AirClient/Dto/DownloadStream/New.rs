use crate::AirError;
use crate::Client::AirClient::Dto::DownloadStreamChunk;
use crate::Vine::Generated::air::DownloadStreamResponse;
use crate::dev_log;
use crate::Client::AirClient::Dto::DownloadStream::Struct;

impl Struct {
	/// Wraps a tonic streaming response.
	pub fn new(Stream:tonic::codec::Streaming<DownloadStreamResponse>) -> Self {
		Self { inner:Stream }
	}
}
